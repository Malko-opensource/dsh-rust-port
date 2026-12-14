use base64::{engine::general_purpose::STANDARD, Engine};
use reqwest::{Client, Url};
use sha2::{Digest, Sha256, Sha512};
use std::{io, path::Path, time::Duration};
use tempfile::NamedTempFile;
use tokio::io::AsyncWriteExt;
use yaml_rust2::Yaml;

#[path = "update_download_contract.rs"]
mod source;

const MAX_BYTES: u64 = 4 * 1024 * 1024 * 1024;

#[derive(Clone)]
enum Checksum {
    Sha512(Vec<u8>),
    Sha256([u8; 32]),
}

fn hex<const N: usize>(value: &str) -> Option<[u8; N]> {
    if value.len() != 2 * N || !value.is_ascii() {
        return None;
    }
    let mut output = [0; N];
    for (index, byte) in output.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&value[2 * index..2 * index + 2], 16).ok()?;
    }
    Some(output)
}

#[derive(Clone)]
pub(super) struct Artifact {
    url: Url,
    checksum: Checksum,
    size: Option<u64>,
    publishers: Vec<String>,
    #[cfg(windows)]
    requires_elevation: bool,
    timeout: Duration,
}

impl Artifact {
    pub(super) fn select(
        doc: &Yaml,
        config: &Yaml,
        base: &Url,
        arch: &str,
        timeout: Duration,
    ) -> Result<Self, String> {
        let listed = doc["files"].as_vec().filter(|items| !items.is_empty());
        let sources = listed
            .map(Vec::as_slice)
            .unwrap_or_else(|| std::slice::from_ref(doc));
        let ext = format!(".{}", source::EXTENSION);
        let mut candidates = Vec::new();
        for entry in sources {
            let key = if listed.is_some() { "url" } else { "path" };
            let raw = entry[key].as_str().ok_or("Invalid installer location")?;
            let mut url = base.join(raw).map_err(|_| "Invalid installer location")?;
            if url.origin() == base.origin() && base.query().is_some() {
                url.set_query(base.query());
            }
            url.set_fragment(None);
            if url.path().to_ascii_lowercase().ends_with(&ext) {
                let matching_arch = raw.contains(arch) || url.path().contains(arch);
                candidates.push((url, entry, matching_arch));
            }
        }
        let (url, entry, _) = candidates
            .iter()
            .find(|(_, _, matching)| *matching)
            .or_else(|| candidates.first())
            .ok_or("No Windows executable update was listed")?;
        if !crate::update_feed::permitted_url(url) {
            return Err("Update download requires HTTPS or local HTTP".into());
        }
        let packages = &doc["packages"];
        if [&packages[arch], &packages["ia32"]]
            .into_iter()
            .any(|row| !row.is_badvalue() && !row.is_null())
        {
            return Err("This update requires a web installer package".into());
        }
        let checksum = if let Some(value) = entry["sha512"].as_str() {
            let bytes = STANDARD
                .decode(value)
                .ok()
                .filter(|result| result.len() == 64)
                .or_else(|| hex::<64>(value).map(|bytes| bytes.to_vec()))
                .ok_or("Invalid installer SHA-512 checksum")?;
            Checksum::Sha512(bytes)
        } else {
            Checksum::Sha256(
                entry["sha2"]
                    .as_str()
                    .and_then(hex::<32>)
                    .ok_or("No trusted installer checksum")?,
            )
        };
        let size = entry["size"]
            .as_i64()
            .map(|bytes| {
                u64::try_from(bytes)
                    .ok()
                    .filter(|bytes| (1..=MAX_BYTES).contains(bytes))
                    .ok_or("Installer size is outside the supported range")
            })
            .transpose()?;
        let publishers = match &config["publisherName"] {
            Yaml::String(publisher) => vec![publisher.clone()],
            Yaml::Array(list) => list
                .iter()
                .map(|value| {
                    value
                        .as_str()
                        .map(str::to_owned)
                        .ok_or("Invalid update publisher")
                })
                .collect::<Result<Vec<_>, _>>()?,
            _ => Vec::new(),
        };
        if publishers.is_empty() || publishers.iter().any(|name| name.trim().is_empty()) {
            return Err("A packaged update publisher is required".into());
        }
        Ok(Self {
            url: url.clone(),
            checksum,
            size,
            publishers,
            #[cfg(windows)]
            requires_elevation: entry["isAdminRightsRequired"].as_bool() == Some(true),
            timeout,
        })
    }

    pub(super) async fn fetch(
        &self,
        directory: &Path,
        mut progress: impl FnMut(Option<f64>) -> Result<(), String>,
        cancelled: impl Fn() -> bool,
    ) -> Result<NamedTempFile, String> {
        tokio::fs::create_dir_all(directory)
            .await
            .map_err(file_error)?;
        let temporary = tempfile::Builder::new()
            .prefix("installer-")
            .suffix(".exe")
            .tempfile_in(directory)
            .map_err(file_error)?;
        let mut file = tokio::fs::File::from_std(temporary.reopen().map_err(file_error)?);
        let origin = self.url.origin();
        let builder = Client::builder()
            .connect_timeout(self.timeout)
            .read_timeout(self.timeout)
            .redirect(reqwest::redirect::Policy::custom(move |attempt| {
                if attempt.previous().len() < 10 && attempt.url().origin() == origin {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }));
        let builder = if self.url.scheme() == "http" {
            builder.no_proxy()
        } else {
            builder
        };
        let client = builder.build().map_err(network_error)?;
        let mut response = client
            .get(self.url.clone())
            .send()
            .await
            .map_err(network_error)?;
        if !response.status().is_success() {
            return Err("Update package request failed".into());
        }
        let content_length = response.content_length();
        if content_length.is_some_and(|size| {
            size > MAX_BYTES || self.size.is_some_and(|expected| expected != size)
        }) {
            return Err("Update package length differs from metadata".into());
        }
        let total = self.size.or(content_length);
        let mut copied = 0;
        let mut sha512 = Sha512::new();
        let mut sha256 = Sha256::new();
        let mut last_percent = 0;
        while let Some(chunk) = response.chunk().await.map_err(network_error)? {
            if cancelled() {
                return Err("Update download stopped".into());
            }
            copied += chunk.len() as u64;
            if copied > MAX_BYTES || total.is_some_and(|size| copied > size) {
                return Err("Update package exceeds its expected length".into());
            }
            match self.checksum {
                Checksum::Sha512(_) => sha512.update(&chunk),
                Checksum::Sha256(_) => sha256.update(&chunk),
            }
            file.write_all(&chunk).await.map_err(file_error)?;
            if let Some(total) = total.filter(|size| *size != 0) {
                let percent = copied * 100 / total;
                if percent != last_percent {
                    progress(Some(percent as f64))?;
                    last_percent = percent;
                }
            }
        }
        if copied == 0 || total.is_some_and(|size| size != copied) {
            return Err("Update package was incomplete".into());
        }
        progress(None)?;
        let matches = match &self.checksum {
            Checksum::Sha512(checksum) => sha512.finalize().as_slice() == checksum,
            Checksum::Sha256(checksum) => sha256.finalize().as_slice() == checksum,
        };
        if !matches {
            return Err("ERR_UPDATER_CHECKSUM_MISMATCH".into());
        }
        file.sync_all().await.map_err(file_error)?;
        drop(file);

        let publishers = self.publishers.clone();
        tauri::async_runtime::spawn_blocking(move || {
            crate::update_signature::verify(temporary.path(), temporary.as_file(), &publishers)?;
            Ok(temporary)
        })
        .await
        .map_err(|_| "Could not verify update signature".to_owned())?
    }
}

fn file_error(error: io::Error) -> String {
    match error.kind() {
        io::ErrorKind::StorageFull => "ENOSPC".into(),
        io::ErrorKind::PermissionDenied => "EACCES".into(),
        _ => format!("Update package storage failed: {error}"),
    }
}

fn network_error(error: reqwest::Error) -> String {
    if error.is_timeout() {
        "ETIMEDOUT".into()
    } else if error.is_connect() || error.is_body() {
        "ERR_CONNECTION_CLOSED".into()
    } else {
        "Update package request failed".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn changed_bytes_never_reach_the_installer_handoff() {
        use std::io::Write;
        let mut staged = tempfile::NamedTempFile::new().unwrap();
        staged.write_all(b"changed").unwrap();
        let artifact = Artifact {
            url: Url::parse("https://example.invalid/update.exe").unwrap(),
            checksum: Checksum::Sha512(Sha512::digest(b"original").to_vec()),
            size: None,
            publishers: vec!["Fixture Company".into()],
            #[cfg(windows)]
            requires_elevation: false,
            timeout: Duration::from_secs(5),
        };
        assert!(
            matches!(artifact.pin(staged), Err(error) if error == "ERR_UPDATER_CHECKSUM_MISMATCH")
        );
    }

    #[test]
    fn chooses_the_original_architecture_and_preserves_feed_query_only_within_origin() {
        let feed = Url::parse("https://example.invalid/releases/stable.yml?audience=one").unwrap();
        let digest = "a".repeat(64);
        let info = crate::update_feed::yaml(&format!(
            "files:\n- url: app-arm64.exe\n  sha2: {digest}\n- url: app-x64.exe\n  sha2: {digest}\n"
        ))
        .unwrap();
        let config = crate::update_feed::yaml("publisherName: Company").unwrap();
        let selected =
            Artifact::select(&info, &config, &feed, "x64", Duration::from_secs(2)).unwrap();
        assert_eq!(
            selected.url.as_str(),
            "https://example.invalid/releases/app-x64.exe?audience=one"
        );
        let info = crate::update_feed::yaml(&format!(
            "path: https://cdn.invalid/app.exe\nsha2: {digest}"
        ))
        .unwrap();
        let selected =
            Artifact::select(&info, &config, &feed, "x64", Duration::from_secs(2)).unwrap();
        assert_eq!(selected.url.as_str(), "https://cdn.invalid/app.exe");
        assert!(Artifact::select(
            &info,
            &crate::update_feed::yaml("{}").unwrap(),
            &feed,
            "x64",
            Duration::from_secs(2)
        )
        .is_err());
    }

    #[tokio::test(flavor = "current_thread")]
    #[cfg_attr(not(windows), ignore = "Windows unsigned update rejection")]
    async fn refuses_to_retain_an_unsigned_artifact_with_the_correct_digest() {
        use std::io::{Read, Write};

        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = server.local_addr().unwrap();
        let body = b"unsigned fixture";
        let thread = std::thread::spawn(move || {
            let (mut stream, _) = server.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = Vec::new();
            while !request.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).unwrap();
                request.push(byte[0]);
                assert!(request.len() < 32 * 1024);
            }
            write!(
                stream,
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                body.len()
            )
            .unwrap();
            stream.write_all(body).unwrap();
        });
        let artifact = Artifact {
            url: Url::parse(&format!("http://{address}/fixture.exe")).unwrap(),
            checksum: Checksum::Sha512(Sha512::digest(body).to_vec()),
            size: Some(body.len() as u64),
            publishers: vec!["Fixture Company".into()],
            #[cfg(windows)]
            requires_elevation: false,
            timeout: Duration::from_secs(5),
        };
        let cache = tempfile::tempdir().unwrap();
        let result = artifact.fetch(cache.path(), |_| Ok(()), || false).await;
        thread.join().unwrap();
        assert_eq!(result.unwrap_err(), "ERR_UPDATER_INVALID_SIGNATURE");
        assert_eq!(std::fs::read_dir(cache.path()).unwrap().count(), 0);
    }
}

pub(super) struct Installer {
    file: std::fs::File,
    path: tempfile::TempPath,
    #[cfg(windows)]
    requires_elevation: bool,
}

impl Artifact {
    pub(super) fn pin(&self, prepared: NamedTempFile) -> Result<Installer, String> {
        use std::io::{Read, Seek};
        let (download, path) = prepared.into_parts();
        drop(download);
        let mut options = std::fs::OpenOptions::new();
        options.read(true);
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            use windows_sys::Win32::Storage::FileSystem::FILE_SHARE_READ;
            options.share_mode(FILE_SHARE_READ);
        }
        let mut file = options.open(&path).map_err(file_error)?;
        let mut sha512 = Sha512::new();
        let mut sha256 = Sha256::new();
        let mut buffer = [0; 64 * 1024];
        let mut size = 0_u64;
        loop {
            let count = file.read(&mut buffer).map_err(file_error)?;
            if count == 0 {
                break;
            }
            size += count as u64;
            if size > MAX_BYTES {
                return Err("Installer exceeds its expected length".into());
            }
            match self.checksum {
                Checksum::Sha512(_) => sha512.update(&buffer[..count]),
                Checksum::Sha256(_) => sha256.update(&buffer[..count]),
            }
        }
        let matches = match &self.checksum {
            Checksum::Sha512(checksum) => sha512.finalize().as_slice() == checksum,
            Checksum::Sha256(checksum) => sha256.finalize().as_slice() == checksum,
        };
        if !matches || size == 0 || self.size.is_some_and(|expected| expected != size) {
            return Err("ERR_UPDATER_CHECKSUM_MISMATCH".into());
        }
        file.rewind().map_err(file_error)?;
        crate::update_signature::verify(&path, &file, &self.publishers)?;
        Ok(Installer {
            file,
            path,
            #[cfg(windows)]
            requires_elevation: self.requires_elevation,
        })
    }
}

impl Installer {
    pub(super) fn restore(self) -> Option<NamedTempFile> {
        let Self { file, path, .. } = self;
        drop(file);
        let file = std::fs::File::open(&path).ok()?;
        Some(NamedTempFile::from_parts(file, path))
    }

    #[cfg(not(windows))]
    pub(super) fn launch(&mut self) -> Result<(), String> {
        Err("NSIS installer handoff requires Windows".into())
    }

    #[cfg(windows)]
    pub(super) fn launch(&mut self) -> Result<(), String> {
        use std::os::windows::ffi::OsStrExt;
        use windows::{
            core::{w, PCWSTR},
            Win32::{
                System::Com::{
                    CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED,
                    COINIT_DISABLE_OLE1DDE,
                },
                UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
            },
        };

        if !self.requires_elevation {
            match std::process::Command::new(&self.path)
                .args(source::INSTALL_ARGS)
                .spawn()
            {
                Ok(_) => {
                    self.path.disable_cleanup(true);
                    return Ok(());
                }
                Err(error) if matches!(error.raw_os_error(), Some(5 | 740)) => {}
                Err(error) => return Err(error.to_string()),
            }
        }
        let path: Vec<_> = self.path.as_os_str().encode_wide().chain([0]).collect();
        let parameters: Vec<_> = source::INSTALL_ARGS
            .join(" ")
            .encode_utf16()
            .chain([0])
            .collect();
        let result = unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE)
                .ok()
                .map_err(|error| error.to_string())?;
            let launched = ShellExecuteW(
                None,
                w!("runas"),
                PCWSTR(path.as_ptr()),
                PCWSTR(parameters.as_ptr()),
                PCWSTR::null(),
                SW_SHOWNORMAL,
            );
            CoUninitialize();
            launched
        };
        if result.0 as isize <= 32 {
            return Err(format!(
                "Windows rejected installer launch ({})",
                result.0 as isize
            ));
        }
        self.path.disable_cleanup(true);
        Ok(())
    }
}
