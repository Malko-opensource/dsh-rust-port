//! Trusted-window original-file operations (original file-actions.ts):
//! `fileSave` downloads a captured source into Downloads or a chosen path,
//! `clipboardImageRead` reads a remote original image for the clipboard.
//!
//! Every call is bound to its invoking document (document_owner.rs); closing
//! or navigating that document cancels network waits, the picker and page
//! transfers at once and removes the partial file.
use crate::document_owner::Document;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::{ipc::InvokeBody, Manager, Webview};

const TRANSFER_HEADER: &str = "x-dsh-file-save-transfer";
const DOCUMENT_HEADER: &str = "x-dsh-document";
/// Largest page chunk; the bridge sends at most 1 MiB and awaits each reply.
const CHUNK_LIMIT: usize = 4 * 1024 * 1024;
const OWNER_REJECTED: &str = "Rejected Platform command";
const REDIRECTS: [u16; 5] = [301, 302, 303, 307, 308];

async fn owner(webview: &Webview, document_id: Option<&str>) -> Result<Document, String> {
    // assertMainApplication: the primary window's invoking top document only.
    Document::bind(webview, document_id.unwrap_or_default())
        .await
        .map_err(|_| OWNER_REJECTED.to_string())
}

fn duration_ms(name: &str, fallback: u64) -> Result<Duration, String> {
    let value = match std::env::var(name) {
        Ok(text) => text.trim().parse::<f64>().unwrap_or(f64::NAN),
        Err(_) => fallback as f64,
    };
    if value.fract() != 0.0 || !(1_000.0..=2_147_483_647.0).contains(&value) {
        return Err(format!(
            "{name} must be an integer from 1000 through 2147483647"
        ));
    }
    Ok(Duration::from_millis(value as u64))
}

fn image_limit() -> Result<usize, String> {
    let value = match std::env::var("DSH_DESKTOP_IMAGE_READ_MAX_BYTES") {
        Ok(text) => text.trim().parse::<f64>().unwrap_or(f64::NAN),
        Err(_) => (64 * 1024 * 1024) as f64,
    };
    if value.fract() != 0.0 || !(1.0..=9_007_199_254_740_991.0).contains(&value) {
        return Err("DSH_DESKTOP_IMAGE_READ_MAX_BYTES must be a positive integer".into());
    }
    Ok(value as usize)
}

// ---------------------------------------------------------------------------
// clipboardImageRead

/// Loopback, private, link-local and unspecified destinations stay unreachable:
/// the original excluded its Host and loopback aliases, and the port must not
/// expose other local HTTP services to the page either.
fn local_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [a, b, ..] = v4.octets();
            v4.is_loopback()
                || v4.is_unspecified()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_broadcast()
                || a == 0
                || (a == 100 && (64..128).contains(&b))
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            let low = std::net::Ipv4Addr::new(
                (s[6] >> 8) as u8,
                s[6] as u8,
                (s[7] >> 8) as u8,
                s[7] as u8,
            );
            let embedded_local = |v4: std::net::Ipv4Addr| local_ip(IpAddr::V4(v4));
            v6.is_loopback()
                || v6.is_unspecified()
                || (s[0] & 0xfe00) == 0xfc00
                || (s[0] & 0xffc0) == 0xfe80
                // IPv4-mapped (::ffff:a.b.c.d) and IPv4-compatible (::a.b.c.d).
                || v6.to_ipv4_mapped().is_some_and(embedded_local)
                || (s[..6] == [0; 6] && embedded_local(low))
                // NAT64: the well-known prefix carries the IPv4 target; the
                // local-use prefix 64:ff9b:1::/48 is site-defined.
                || (s[..6] == [0x64, 0xff9b, 0, 0, 0, 0] && embedded_local(low))
                || (s[0] == 0x64 && s[1] == 0xff9b && s[2] == 1)
                // 6to4 (2002:AABB:CCDD::/48) embeds its IPv4 relay.
                || (s[0] == 0x2002
                    && embedded_local(std::net::Ipv4Addr::new(
                        (s[1] >> 8) as u8,
                        s[1] as u8,
                        (s[2] >> 8) as u8,
                        s[2] as u8,
                    )))
        }
    }
}

/// `Some(ip)` for an IP literal host, `None` for a domain name.
fn literal_ip(url: &reqwest::Url) -> Option<IpAddr> {
    let host = url.host_str()?;
    host.trim_start_matches('[')
        .trim_end_matches(']')
        .parse()
        .ok()
}

fn checked_image_url(value: &str) -> Result<reqwest::Url, String> {
    let url = reqwest::Url::parse(value).map_err(|_| "Invalid image URL".to_string())?;
    let local = match (url.host_str(), literal_ip(&url)) {
        (None, _) => true,
        (Some(_), Some(ip)) => local_ip(ip),
        (Some(name), None) => {
            let name = name.trim_end_matches('.').to_ascii_lowercase();
            name == "localhost" || name.ends_with(".localhost")
        }
    };
    if !matches!(url.scheme(), "https" | "http")
        || !url.username().is_empty()
        || url.password().is_some()
        || local
    {
        return Err("Invalid image URL".into());
    }
    Ok(url)
}

/// Resolve once and pin the connection to the checked addresses, so a DNS
/// answer cannot switch to a local address between the check and the request.
/// Like the original main-process fetch, no system proxy is used.
async fn pinned_client(url: &reqwest::Url) -> Result<reqwest::Client, String> {
    let builder = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .referer(false)
        .no_proxy();
    let (Some(name), None) = (url.host_str(), literal_ip(url)) else {
        return builder.build().map_err(|e| e.to_string());
    };
    let name = name.to_owned();
    let port = url.port_or_known_default().unwrap_or(443);
    let lookup = name.clone();
    let addresses: Vec<SocketAddr> = tauri::async_runtime::spawn_blocking(move || {
        std::net::ToSocketAddrs::to_socket_addrs(&(lookup.as_str(), port)).map(|a| a.collect())
    })
    .await
    .map_err(|e| e.to_string())?
    .map_err(|e| e.to_string())?;
    if addresses.is_empty() || addresses.iter().any(|a| local_ip(a.ip())) {
        return Err("Invalid image URL".into());
    }
    builder
        .resolve_to_addrs(&name, &addresses)
        .build()
        .map_err(|e| e.to_string())
}

async fn read_image(mut url: reqwest::Url, limit: usize) -> Result<(String, Vec<u8>), String> {
    let mut redirects = 0;
    let mut response = loop {
        let response = pinned_client(&url)
            .await?
            .get(url.clone())
            .send()
            .await
            .map_err(|e| e.to_string())?;
        if !REDIRECTS.contains(&response.status().as_u16()) {
            break response;
        }
        let location = response
            .headers()
            .get(reqwest::header::LOCATION)
            .and_then(|v| v.to_str().ok());
        let (Some(location), true) = (location, redirects < 20) else {
            return Err("Invalid image redirect".to_string());
        };
        url = checked_image_url(
            url.join(location)
                .map_err(|_| "Invalid image URL")?
                .as_str(),
        )?;
        redirects += 1;
    };
    if !response.status().is_success() {
        return Err("Original image unavailable".to_string());
    }
    let media_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_owned();
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|e| e.to_string())? {
        if bytes.len() + chunk.len() > limit {
            return Err("Original image exceeds the download limit".to_string());
        }
        bytes.extend_from_slice(&chunk);
    }
    Ok((media_type, bytes))
}

#[tauri::command]
pub(crate) async fn shell_clipboard_image_read(
    webview: Webview,
    document_id: Option<String>,
    url: Value,
) -> Result<tauri::ipc::Response, String> {
    let document = owner(&webview, document_id.as_deref()).await?;
    let Some(value) = url.as_str() else {
        return Err("Invalid image URL".into());
    };
    let url = checked_image_url(value)?;
    let timeout = duration_ms("DSH_DESKTOP_IMAGE_READ_TIMEOUT_MS", 30_000)?;
    let limit = image_limit()?;
    let (media_type, bytes) = tokio::select! {
        biased;
        _ = document.closed() => return Err("This operation was aborted".into()),
        read = tokio::time::timeout(timeout, read_image(url, limit)) => read
            .map_err(|_| "The operation was aborted due to timeout".to_string())??,
    };
    document
        .confirm(&webview)
        .await
        .map_err(|_| OWNER_REJECTED.to_string())?;
    // Length-prefixed media type, then the original bytes (desktop-file-actions.js).
    let mut body = Vec::with_capacity(4 + media_type.len() + bytes.len());
    body.extend_from_slice(&(media_type.len() as u32).to_le_bytes());
    body.extend_from_slice(media_type.as_bytes());
    body.extend_from_slice(&bytes);
    Ok(tauri::ipc::Response::new(body))
}

// ---------------------------------------------------------------------------
// fileSave

#[derive(Debug, PartialEq)]
struct SaveRequest {
    url: reqwest::Url,
    name: Option<String>,
    media_type: Option<String>,
    save_as: bool,
}

fn save_request(value: &Value) -> Result<SaveRequest, String> {
    let invalid = || "Invalid file save request".to_string();
    let object = value.as_object().ok_or_else(invalid)?;
    let text = |key: &str| -> Result<Option<String>, String> {
        match object.get(key) {
            None => Ok(None),
            Some(Value::String(s)) => Ok(Some(s.clone())),
            Some(_) => Err(invalid()),
        }
    };
    let Some(Value::String(url)) = object.get("url") else {
        return Err(invalid());
    };
    // Page sources carry their bytes as chunks: bound the URL before parsing it.
    // The scheme is read as the URL parser reads it: leading C0 controls and
    // spaces are stripped and tabs and newlines are ignored.
    let scheme: String = url
        .trim_start_matches(|c: char| c <= ' ')
        .chars()
        .filter(|c| !matches!(c, '\t' | '\n' | '\r'))
        .take(5)
        .collect();
    let page_source = scheme.eq_ignore_ascii_case("blob:") || scheme.eq_ignore_ascii_case("data:");
    if page_source && url.len() > PAGE_SOURCE_URL_LIMIT {
        return Err(invalid());
    }
    let name = text("name")?;
    let media_type = text("mediaType")?;
    let save_as = match object.get("mode").and_then(Value::as_str) {
        Some("download") => false,
        Some("saveAs") => true,
        _ => return Err(invalid()),
    };
    let url = reqwest::Url::parse(url).map_err(|_| "Invalid URL".to_string())?;
    if matches!(url.scheme(), "blob" | "data") && url.as_str().len() > PAGE_SOURCE_URL_LIMIT {
        return Err(invalid());
    }
    if !matches!(url.scheme(), "https" | "http" | "blob" | "data")
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return Err("Unsupported file source".into());
    }
    Ok(SaveRequest {
        url,
        name,
        media_type,
        save_as,
    })
}

fn percent_decode(value: &str) -> Option<String> {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            let hex = std::str::from_utf8(bytes.get(i + 1..i + 3)?).ok()?;
            out.push(u8::from_str_radix(hex, 16).ok()?);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

/// RFC 6266 parameters: `filename*=UTF-8''…` wins over a quoted or token
/// `filename=`; semicolons inside quotes do not split parameters.
fn disposition_name(header: Option<&str>) -> Option<String> {
    let mut params: Vec<(String, String)> = Vec::new();
    let mut chars = header?.chars().peekable();
    let mut first = true;
    loop {
        let mut key = String::new();
        while let Some(&c) = chars.peek() {
            if c == ';' || c == '=' {
                break;
            }
            key.push(c);
            chars.next();
        }
        let mut value = String::new();
        if chars.peek() == Some(&'=') {
            chars.next();
            while chars.peek() == Some(&' ') {
                chars.next();
            }
            if chars.peek() == Some(&'"') {
                chars.next();
                while let Some(c) = chars.next() {
                    match c {
                        '\\' => value.extend(chars.next()),
                        '"' => break,
                        c => value.push(c),
                    }
                }
                while chars.peek().is_some_and(|&c| c != ';') {
                    chars.next();
                }
            } else {
                while let Some(&c) = chars.peek() {
                    if c == ';' {
                        break;
                    }
                    value.push(c);
                    chars.next();
                }
            }
        }
        if !first {
            params.push((key.trim().to_ascii_lowercase(), value.trim().to_owned()));
        }
        first = false;
        if chars.next().is_none() {
            break;
        }
    }
    let extended = params
        .iter()
        .find(|(k, _)| k == "filename*")
        .and_then(|(_, v)| {
            let (charset, rest) = v.split_once('\'')?;
            let (_, encoded) = rest.split_once('\'')?;
            if charset.eq_ignore_ascii_case("utf-8") {
                percent_decode(encoded)
            } else {
                None
            }
        });
    extended
        .or_else(|| {
            params
                .into_iter()
                .find(|(k, _)| k == "filename")
                .map(|(_, v)| v)
        })
        .filter(|v| !v.is_empty())
}

fn url_name(url: &reqwest::Url) -> Option<String> {
    if !matches!(url.scheme(), "http" | "https") {
        return None;
    }
    url.path_segments()?
        .next_back()
        .filter(|s| !s.is_empty())
        .and_then(percent_decode)
}

/// Bytes sink over the destination's own handle. Tests substitute a writer
/// whose errors surface late, as a buffered writer's would.
trait Sink: std::io::Write + Send + 'static {
    fn file(&self) -> &std::fs::File;
}

impl Sink for std::fs::File {
    fn file(&self) -> &std::fs::File {
        self
    }
}

/// File identity on Unix, where the handle cannot pin its directory entry:
/// every move is followed by a comparison with the open handle's identity.
#[cfg(unix)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Identity(u64, u64);

#[cfg(unix)]
fn identity(meta: &std::fs::Metadata) -> Identity {
    use std::os::unix::fs::MetadataExt;
    Identity(meta.dev(), meta.ino())
}

#[cfg(unix)]
fn create_exclusive(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
}

/// Without FILE_SHARE_DELETE nobody else can rename or delete the entry while
/// the handle is open; the shell renames and deletes it through the handle.
#[cfg(windows)]
fn create_exclusive(path: &Path) -> std::io::Result<std::fs::File> {
    use std::os::windows::fs::OpenOptionsExt;
    use windows_sys::Win32::Storage::FileSystem::{
        DELETE, FILE_GENERIC_WRITE, FILE_READ_ATTRIBUTES, FILE_SHARE_READ,
    };
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .access_mode(FILE_GENERIC_WRITE | FILE_READ_ATTRIBUTES | DELETE)
        .share_mode(FILE_SHARE_READ)
        .open(path)
}

#[cfg(windows)]
fn rename_handle(file: &std::fs::File, to: &Path, replace: bool) -> std::io::Result<()> {
    use std::os::windows::{ffi::OsStrExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::{
        FileRenameInfo, SetFileInformationByHandle, FILE_RENAME_INFO,
    };
    let name: Vec<u16> = to.as_os_str().encode_wide().collect();
    let header = std::mem::offset_of!(FILE_RENAME_INFO, FileName);
    let size = header + (name.len() + 1) * std::mem::size_of::<u16>();
    // u64 storage keeps the variable-length structure aligned.
    let mut buffer = vec![0u64; size.div_ceil(8)];
    let info = buffer.as_mut_ptr().cast::<FILE_RENAME_INFO>();
    unsafe {
        (*info).Anonymous.ReplaceIfExists = replace;
        (*info).RootDirectory = std::ptr::null_mut();
        (*info).FileNameLength = (name.len() * std::mem::size_of::<u16>()) as u32;
        std::ptr::copy_nonoverlapping(
            name.as_ptr(),
            std::ptr::addr_of_mut!((*info).FileName).cast::<u16>(),
            name.len(),
        );
        if SetFileInformationByHandle(
            file.as_raw_handle() as _,
            FileRenameInfo,
            info as *const _,
            size as u32,
        ) == 0
        {
            return Err(std::io::Error::last_os_error());
        }
    }
    Ok(())
}

#[cfg(windows)]
fn delete_handle(file: &std::fs::File) -> std::io::Result<()> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::Storage::FileSystem::{
        FileDispositionInfo, SetFileInformationByHandle, FILE_DISPOSITION_INFO,
    };
    let info = FILE_DISPOSITION_INFO { DeleteFile: true };
    if unsafe {
        SetFileInformationByHandle(
            file.as_raw_handle() as _,
            FileDispositionInfo,
            &info as *const _ as *const _,
            std::mem::size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
    } == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    Ok(())
}

const INTERRUPTED: &str = "File download interrupted";

/// An exclusively created destination, written only through its own handle.
/// Download mode writes the reserved name in place; save-as writes a hidden
/// partial beside the chosen path and moves it there only once complete.
struct Target<S: Sink = std::fs::File> {
    destination: PathBuf,
    written: PathBuf,
    #[cfg(unix)]
    identity: Identity,
    sink: Arc<Mutex<S>>,
}

impl Target {
    /// The first free `name`, `name (1)`, ... in `directory` (download mode).
    /// Synchronous on purpose: a reservation is never left behind by a
    /// cancelled await between its creation and its owner.
    fn reserve(directory: &Path, name: &str) -> Result<Self, String> {
        let (stem, extension) = match name.rfind('.') {
            Some(dot) if dot > 0 => (&name[..dot], &name[dot..]),
            _ => (name, ""),
        };
        for index in 0u32.. {
            let candidate = if index == 0 {
                directory.join(format!("{stem}{extension}"))
            } else {
                directory.join(format!("{stem} ({index}){extension}"))
            };
            match create_exclusive(&candidate) {
                Ok(file) => return Self::open(candidate.clone(), candidate, file),
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error.to_string()),
            }
        }
        unreachable!()
    }

    /// A save-as target replaces the chosen path only after every byte arrived.
    fn partial(destination: PathBuf) -> Result<Self, String> {
        let written = private_beside(&destination);
        let file = create_exclusive(&written).map_err(|e| e.to_string())?;
        Self::open(destination, written, file)
    }
}

/// A fresh private name beside `path`, short whatever the user's file name.
fn private_beside(path: &Path) -> PathBuf {
    path.with_file_name(format!(".dsh-{}.part", uuid::Uuid::new_v4().simple()))
}

/// How `rename_exclusive` placed the file at `to`.
#[cfg(unix)]
#[derive(Debug, PartialEq)]
enum Staged {
    /// `from` was renamed to `to`.
    Moved,
    /// `to` is a new hard link; `from` still exists and the caller decides
    /// whether to unlink it after verifying `to`.
    Linked,
}

/// Place `from` at `to` without ever replacing an existing `to`.
#[cfg(unix)]
fn rename_exclusive(from: &Path, to: &Path) -> std::io::Result<Staged> {
    use std::ffi::{c_char, c_int, c_uint, CString};
    use std::os::unix::ffi::OsStrExt;
    let text = |path: &Path| {
        CString::new(path.as_os_str().as_bytes())
            .map_err(|_| std::io::Error::from(std::io::ErrorKind::InvalidInput))
    };
    let (source, target) = (text(from)?, text(to)?);
    #[cfg(target_os = "macos")]
    {
        unsafe extern "C" {
            fn renamex_np(from: *const c_char, to: *const c_char, flags: c_uint) -> c_int;
        }
        const RENAME_EXCL: c_uint = 0x4;
        if unsafe { renamex_np(source.as_ptr(), target.as_ptr(), RENAME_EXCL) } == 0 {
            return Ok(Staged::Moved);
        }
        let error = std::io::Error::last_os_error();
        // ENOTSUP: the volume cannot do an exclusive rename; link instead.
        if error.raw_os_error() != Some(45) {
            return Err(error);
        }
    }
    #[cfg(target_os = "linux")]
    {
        unsafe extern "C" {
            fn renameat2(
                old_dir: c_int,
                old: *const c_char,
                new_dir: c_int,
                new: *const c_char,
                flags: c_uint,
            ) -> c_int;
        }
        const AT_FDCWD: c_int = -100;
        const RENAME_NOREPLACE: c_uint = 1;
        if unsafe {
            renameat2(
                AT_FDCWD,
                source.as_ptr(),
                AT_FDCWD,
                target.as_ptr(),
                RENAME_NOREPLACE,
            )
        } == 0
        {
            return Ok(Staged::Moved);
        }
        let error = std::io::Error::last_os_error();
        // EINVAL / ENOSYS: the filesystem or kernel lacks the flag; link instead.
        if !matches!(error.raw_os_error(), Some(22) | Some(38)) {
            return Err(error);
        }
    }
    let _ = (source, target);
    std::fs::hard_link(from, to)?;
    Ok(Staged::Linked)
}

impl<S: Sink> Target<S> {
    fn open(destination: PathBuf, written: PathBuf, sink: S) -> Result<Self, String> {
        Ok(Self {
            destination,
            #[cfg(unix)]
            identity: identity(&sink.file().metadata().map_err(|e| e.to_string())?),
            written,
            sink: Arc::new(Mutex::new(sink)),
        })
    }

    async fn write(&mut self, bytes: Vec<u8>) -> Result<(), String> {
        let sink = self.sink.clone();
        tauri::async_runtime::spawn_blocking(move || sink.lock().unwrap().write_all(&bytes))
            .await
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())
    }

    /// The entry at `path` is still the file this handle created.
    #[cfg(unix)]
    fn owns(&self, path: &Path) -> bool {
        std::fs::symlink_metadata(path).is_ok_and(|meta| identity(&meta) == self.identity)
    }

    /// Move the written file to a fresh private name without replacing
    /// anything, then verify through the open handle's identity that the entry
    /// now there is this file. `false` means no file of ours was found.
    #[cfg(unix)]
    fn stage(&mut self) -> Result<bool, String> {
        if !self.owns(&self.written) {
            return Ok(false);
        }
        let staged = private_beside(&self.written);
        let how = match rename_exclusive(&self.written, &staged) {
            Ok(how) => how,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(error) => return Err(error.to_string()),
        };
        let ours = self.owns(&staged);
        if how == Staged::Linked {
            // The staged link is known from here on: it is removed unless it is
            // verified as this file and the source name is unlinked after it.
            if !ours {
                let _ = std::fs::remove_file(&staged);
                return Ok(false);
            }
            if let Err(error) = std::fs::remove_file(&self.written) {
                let _ = std::fs::remove_file(&staged);
                return Err(error.to_string());
            }
        } else if !ours {
            return Ok(false);
        }
        self.written = staged;
        Ok(true)
    }

    fn place_blocking(&mut self) -> Result<(), String> {
        #[cfg(unix)]
        {
            if self.written == self.destination {
                return if self.owns(&self.destination) {
                    Ok(())
                } else {
                    Err(INTERRUPTED.into())
                };
            }
            // Verify under a fresh private name first; only the verified file
            // takes part in the single replacing rename onto the chosen path.
            if !self.stage()? {
                return Err(INTERRUPTED.into());
            }
            std::fs::rename(&self.written, &self.destination).map_err(|e| e.to_string())?;
            self.written = self.destination.clone();
            Ok(())
        }
        #[cfg(windows)]
        {
            if self.written != self.destination {
                rename_handle(self.sink.lock().unwrap().file(), &self.destination, true)
                    .map_err(|e| e.to_string())?;
                self.written = self.destination.clone();
            }
            Ok(())
        }
    }

    /// Remove the written file, and only the file created here.
    fn discard_blocking(&mut self) -> Result<(), String> {
        let failed = |error: String| {
            format!("File download failed and its partial file could not be removed: {error}")
        };
        #[cfg(unix)]
        {
            // Unlink only through the verified staged name; a missing or
            // foreign entry is left alone, other failures are reported.
            match self.stage() {
                Ok(true) => std::fs::remove_file(&self.written).map_err(|e| failed(e.to_string())),
                Ok(false) => Ok(()),
                Err(error) => Err(failed(error)),
            }
        }
        #[cfg(windows)]
        {
            delete_handle(self.sink.lock().unwrap().file()).map_err(|e| failed(e.to_string()))
        }
    }

    async fn discard(mut self) -> Result<(), String> {
        tauri::async_runtime::spawn_blocking(move || self.discard_blocking())
            .await
            .map_err(|e| e.to_string())?
    }

    /// Settle every byte, confirm the invoking document after that wait, then
    /// place the file only while the document is still live. Any failure or
    /// cancellation removes the partial file. `None` means cancelled.
    async fn commit(
        mut self,
        webview: Option<&Webview>,
        document: &Document,
    ) -> Result<Option<PathBuf>, String> {
        // Checked flush and sync: no late write error can let a short file through.
        let settled = {
            let sink = self.sink.clone();
            tauri::async_runtime::spawn_blocking(move || {
                let mut sink = sink.lock().unwrap();
                sink.flush().map_err(|e| e.to_string())?;
                sink.file().sync_all().map_err(|e| e.to_string())
            })
            .await
            .map_err(|e| e.to_string())
            .and_then(|r| r)
        };
        if let Err(error) = settled {
            self.discard().await?;
            return Err(error);
        }
        let confirmed = match webview {
            Some(webview) => document.confirm(webview).await.is_ok(),
            None => document.live(),
        };
        if !confirmed {
            self.discard().await?;
            return Ok(None);
        }
        let liveness = document.liveness();
        tauri::async_runtime::spawn_blocking(move || {
            if !liveness.live() {
                return self.discard_blocking().map(|()| None);
            }
            match self.place_blocking() {
                Ok(()) => Ok(Some(self.destination.clone())),
                Err(error) => {
                    self.discard_blocking()?;
                    Err(error)
                }
            }
        })
        .await
        .map_err(|e| e.to_string())?
    }
}

/// A picker for save-as, otherwise the next free Downloads name. `None` means
/// the user cancelled the picker. A dropped picker future ignores its late
/// result: nothing is created until a path comes back.
async fn destination(
    webview: &Webview,
    save_as: bool,
    name: &str,
) -> Result<Option<Target>, String> {
    let downloads = webview
        .app_handle()
        .path()
        .download_dir()
        .map_err(|e| e.to_string())?;
    if save_as {
        let window = webview.window();
        let chosen = rfd::AsyncFileDialog::new()
            .set_parent(&window)
            .set_can_create_directories(true)
            .set_directory(&downloads)
            .set_file_name(name)
            .save_file()
            .await;
        return match chosen {
            Some(handle) => Target::partial(handle.path().to_owned()).map(Some),
            None => Ok(None),
        };
    }
    std::fs::create_dir_all(&downloads).map_err(|e| e.to_string())?;
    Target::reserve(&downloads, name).map(Some)
}

fn resolved_name(
    save: &SaveRequest,
    header_name: Option<&str>,
    media_type: Option<&str>,
) -> String {
    let url_name = url_name(&save.url);
    crate::file_drag_files::file_name(
        save.name.as_deref().or(header_name).or(url_name.as_deref()),
        media_type
            .filter(|t| !t.is_empty())
            .or(save.media_type.as_deref())
            .unwrap_or(""),
        None,
    )
}

enum Outcome {
    Saved,
    Cancelled,
}

fn download_client() -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .referer(false)
        .build()
        .map_err(|error| error.to_string())
}

fn redirect_target(current: &reqwest::Url, response: &reqwest::Response) -> Option<reqwest::Url> {
    response
        .headers()
        .get(reqwest::header::LOCATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|location| current.join(location).ok())
        .filter(|next| {
            matches!(next.scheme(), "http" | "https")
                && next.username().is_empty()
                && next.password().is_none()
        })
}

/// http(s): follow validated redirects until the response starts, then stream it.
async fn remote_save(
    webview: &Webview,
    save: &SaveRequest,
    slot: &mut Option<Target>,
) -> Result<Outcome, String> {
    let started = duration_ms("DSH_DESKTOP_FILE_DOWNLOAD_TIMEOUT_MS", 300_000)?;
    let client = download_client()?;
    let start = async {
        let mut url = save.url.clone();
        for _ in 0..=20 {
            let response = client
                .get(url.clone())
                .send()
                .await
                .map_err(|_| "File download interrupted".to_string())?;
            if !REDIRECTS.contains(&response.status().as_u16()) {
                return Ok(response);
            }
            url = redirect_target(&url, &response).ok_or("File download interrupted")?;
        }
        Err("File download interrupted".to_string())
    };
    let mut response = tokio::time::timeout(started, start)
        .await
        .map_err(|_| "File download timed out".to_string())??;
    if !response.status().is_success() {
        return Err("File download interrupted".into());
    }
    let header = |name: reqwest::header::HeaderName| {
        response
            .headers()
            .get(name)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned)
    };
    let media = header(reqwest::header::CONTENT_TYPE);
    let disposition = disposition_name(header(reqwest::header::CONTENT_DISPOSITION).as_deref());
    let name = resolved_name(save, disposition.as_deref(), media.as_deref());
    let Some(target) = destination(webview, save.save_as, &name).await? else {
        return Ok(Outcome::Cancelled);
    };
    let target = slot.insert(target);
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| "File download interrupted".to_string())?
    {
        target.write(chunk.to_vec()).await?;
    }
    Ok(Outcome::Saved)
}

/// Page transfers stay bounded: a few at once per document, and a cumulative
/// size well beyond ordinary page-held files.
const PAGE_TRANSFERS_PER_DOCUMENT: usize = 4;
const PAGE_TRANSFER_LIMIT: u64 = 8 * 1024 * 1024 * 1024;

/// blob:/data: bytes stream from the page in bounded chunks.
struct PageTransfer {
    document_id: String,
    document: Option<Document>,
    target: Option<Target>,
    received: u64,
    finished: tokio::sync::watch::Sender<bool>,
    touched: tokio::time::Instant,
}

type Entry = Arc<tokio::sync::Mutex<PageTransfer>>;

/// Open page transfers by unguessable id.
#[derive(Default)]
pub(crate) struct Transfers {
    active: Mutex<HashMap<String, (String, Entry)>>,
    /// Transfers being opened (picker or reservation pending), per document.
    opening: Mutex<HashMap<String, usize>>,
}

/// Capacity held for one transfer while its destination is chosen.
struct Slot<'a> {
    transfers: &'a Transfers,
    owner: String,
    held: bool,
}

impl Drop for Slot<'_> {
    fn drop(&mut self) {
        if self.held {
            release(&mut self.transfers.opening.lock().unwrap(), &self.owner);
        }
    }
}

fn release(opening: &mut HashMap<String, usize>, owner: &str) {
    if let Some(count) = opening.get_mut(owner) {
        *count -= 1;
        if *count == 0 {
            opening.remove(owner);
        }
    }
}

impl Transfers {
    /// Hold capacity before any picker opens or any file is reserved.
    fn reserve(&self, owner: &str) -> Option<Slot<'_>> {
        let active = self.active.lock().unwrap();
        let mut opening = self.opening.lock().unwrap();
        let owned = active.values().filter(|(o, _)| o == owner).count()
            + opening.get(owner).copied().unwrap_or(0);
        if owned >= PAGE_TRANSFERS_PER_DOCUMENT {
            return None;
        }
        *opening.entry(owner.to_owned()).or_default() += 1;
        Some(Slot {
            transfers: self,
            owner: owner.to_owned(),
            held: true,
        })
    }

    fn insert(&self, mut slot: Slot<'_>, transfer: PageTransfer) -> String {
        let mut active = self.active.lock().unwrap();
        release(&mut self.opening.lock().unwrap(), &slot.owner);
        slot.held = false;
        let id = uuid::Uuid::new_v4().simple().to_string();
        let owner = transfer.document_id.clone();
        active.insert(
            id.clone(),
            (owner, Arc::new(tokio::sync::Mutex::new(transfer))),
        );
        id
    }
    fn take(&self, id: &str) -> Option<Entry> {
        self.active
            .lock()
            .unwrap()
            .remove(id)
            .map(|(_, entry)| entry)
    }
    fn get(&self, id: &str) -> Option<Entry> {
        self.active
            .lock()
            .unwrap()
            .get(id)
            .map(|(_, entry)| entry.clone())
    }

    /// Cancel a page transfer as soon as its document closes or it stalls.
    async fn watch(&self, id: &str, idle: Duration) {
        let Some(entry) = self.get(id) else { return };
        let (closed, mut finished) = {
            let transfer = entry.lock().await;
            let Some(document) = transfer.document.as_ref() else {
                return;
            };
            (document.closed_owned(), transfer.finished.subscribe())
        };
        let finished = async move { finished.wait_for(|done| *done).await.is_ok() };
        tokio::pin!(closed, finished);
        loop {
            let deadline = entry.lock().await.touched + idle;
            tokio::select! {
                _ = &mut closed => break,
                _ = &mut finished => return,
                _ = tokio::time::sleep_until(deadline) => {
                    if entry.lock().await.touched + idle <= tokio::time::Instant::now() {
                        break;
                    }
                }
            }
        }
        self.abandon(id).await;
    }

    async fn abandon(&self, id: &str) {
        if let Some(entry) = self.take(id) {
            let target = {
                let mut transfer = entry.lock().await;
                transfer.finished.send_replace(true);
                transfer.target.take()
            };
            if let Some(target) = target {
                if let Err(error) = target.discard().await {
                    eprintln!("{error}");
                }
            }
        }
    }

    async fn chunk(&self, id: &str, document_id: &str, bytes: &[u8]) -> Result<Value, String> {
        if bytes.len() > CHUNK_LIMIT {
            return Err("Invalid file save request".into());
        }
        let entry = self.get(id).ok_or(INTERRUPTED)?;
        let mut transfer = entry.lock().await;
        if transfer.document_id != document_id
            || !transfer.document.as_ref().is_some_and(Document::live)
        {
            return Err(OWNER_REJECTED.into());
        }
        transfer.received += bytes.len() as u64;
        if transfer.received > PAGE_TRANSFER_LIMIT {
            self.fail(id, transfer).await;
            return Err("File exceeds the save limit".into());
        }
        transfer.touched = tokio::time::Instant::now();
        let written = match transfer.target.as_mut() {
            Some(target) => target.write(bytes.to_vec()).await,
            None => Err(INTERRUPTED.into()),
        };
        if let Err(error) = written {
            // A failed write may have been partial: the transfer can never commit.
            self.fail(id, transfer).await;
            return Err(error);
        }
        Ok(Value::Null)
    }

    /// End a transfer from inside its own lock: the target is taken before the
    /// lock is released, so a concurrent `finish` can never commit it.
    async fn fail(&self, id: &str, mut transfer: tokio::sync::MutexGuard<'_, PageTransfer>) {
        let target = transfer.target.take();
        transfer.finished.send_replace(true);
        drop(transfer);
        self.take(id);
        if let Some(target) = target {
            if let Err(error) = target.discard().await {
                eprintln!("{error}");
            }
        }
    }

    /// Detach a transfer owned by `document_id`.
    async fn finish(&self, id: &str, document_id: &str) -> Result<(Document, Target), String> {
        let entry = self.get(id).ok_or(INTERRUPTED)?;
        if entry.lock().await.document_id != document_id {
            return Err(OWNER_REJECTED.into());
        }
        let entry = self.take(id).ok_or(INTERRUPTED)?;
        let mut transfer = entry.lock().await;
        transfer.finished.send_replace(true);
        let target = transfer.target.take().ok_or(INTERRUPTED)?;
        let document = transfer.document.take().ok_or(INTERRUPTED)?;
        Ok((document, target))
    }
}

/// Longest blob: or placeholder data: URL accepted when a page transfer opens;
/// the bytes themselves always arrive as chunks.
const PAGE_SOURCE_URL_LIMIT: usize = 2048;

async fn begin_page(
    webview: &Webview,
    document: Document,
    document_id: &str,
    save: SaveRequest,
    source_type: Option<&str>,
) -> Result<Value, String> {
    let idle = duration_ms("DSH_DESKTOP_FILE_DOWNLOAD_TIMEOUT_MS", 300_000)?;
    let transfers = webview.state::<Transfers>();
    let Some(slot) = transfers.reserve(document_id) else {
        return Err("Too many file saves are in progress".into());
    };
    let name = resolved_name(&save, None, source_type);
    let target = tokio::select! {
        biased;
        _ = document.closed() => return Ok(json!({"status": "cancelled"})),
        target = destination(webview, save.save_as, &name) => target?,
    };
    let Some(target) = target else {
        return Ok(json!({"status": "cancelled"}));
    };
    if !document.live() {
        target.discard().await?;
        return Ok(json!({"status": "cancelled"}));
    }
    let transfer = PageTransfer {
        document_id: document_id.to_owned(),
        document: Some(document),
        target: Some(target),
        received: 0,
        finished: tokio::sync::watch::channel(false).0,
        touched: tokio::time::Instant::now(),
    };
    let id = transfers.insert(slot, transfer);
    let app = webview.app_handle().clone();
    let watched = id.clone();
    tauri::async_runtime::spawn(
        async move { app.state::<Transfers>().watch(&watched, idle).await },
    );
    Ok(json!({"transfer": id}))
}

fn saved(path: Option<PathBuf>) -> Value {
    match path {
        Some(path) => json!({"status": "saved", "path": path.to_string_lossy()}),
        None => json!({"status": "cancelled"}),
    }
}

async fn end_page(
    webview: &Webview,
    id: &str,
    document_id: &str,
    complete: bool,
) -> Result<Value, String> {
    let (document, target) = webview.state::<Transfers>().finish(id, document_id).await?;
    if !complete {
        target.discard().await?;
        return Ok(json!({"status": "cancelled"}));
    }
    target.commit(Some(webview), &document).await.map(saved)
}

fn header<'a>(request: &'a tauri::ipc::Request<'_>, name: &str) -> Option<&'a str> {
    request.headers().get(name).and_then(|v| v.to_str().ok())
}

/// One command, as the original fileSave: JSON `{documentId, request}` saves an
/// http(s) source or opens a page transfer for blob:/data:, raw bodies carry
/// page chunks, and JSON `{documentId, transfer, complete}` finishes one.
#[tauri::command]
pub(crate) async fn shell_file_save(
    webview: Webview,
    request: tauri::ipc::Request<'_>,
) -> Result<Value, String> {
    // Chunks and completion stay with the transfer's own document.
    if !crate::shell_window::primary_document(&webview) {
        return Err(OWNER_REJECTED.into());
    }
    let args = match request.body() {
        InvokeBody::Raw(bytes) => {
            let id = header(&request, TRANSFER_HEADER).ok_or("Invalid file save request")?;
            let document_id = header(&request, DOCUMENT_HEADER).unwrap_or_default();
            return webview
                .state::<Transfers>()
                .chunk(id, document_id, bytes)
                .await;
        }
        InvokeBody::Json(args) => args,
    };
    let document_id = args
        .get("documentId")
        .and_then(Value::as_str)
        .unwrap_or_default();
    if let Some(id) = args.get("transfer").and_then(Value::as_str) {
        let complete = args
            .get("complete")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        return end_page(&webview, id, document_id, complete).await;
    }
    let document = owner(&webview, Some(document_id)).await?;
    let save = save_request(args.get("request").unwrap_or(&Value::Null))?;
    if !matches!(save.url.scheme(), "http" | "https") {
        let source_type = args.get("sourceType").and_then(Value::as_str);
        return begin_page(&webview, document, document_id, save, source_type).await;
    }
    let mut slot = None;
    let outcome = tokio::select! {
        biased;
        _ = document.closed() => Ok(Outcome::Cancelled),
        outcome = remote_save(&webview, &save, &mut slot) => outcome,
    };
    match (outcome, slot) {
        (Ok(Outcome::Saved), Some(target)) => {
            target.commit(Some(&webview), &document).await.map(saved)
        }
        (Ok(_), target) => {
            if let Some(target) = target {
                target.discard().await?;
            }
            Ok(json!({"status": "cancelled"}))
        }
        (Err(error), target) => {
            if let Some(target) = target {
                target.discard().await?;
            }
            Err(error)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_requests_follow_the_original_shape_and_schemes() {
        let ok = save_request(
            &json!({"url":"blob:http://tauri.localhost/x","mode":"saveAs","name":"a.png"}),
        )
        .unwrap();
        assert!(ok.save_as && ok.name.as_deref() == Some("a.png") && ok.media_type.is_none());
        for bad in [
            json!(null),
            json!({"url":"https://a/b"}),
            json!({"url":"https://a/b","mode":"open"}),
            json!({"url":"https://a/b","mode":"download","name":1}),
            json!({"url":3,"mode":"download"}),
        ] {
            assert_eq!(save_request(&bad).unwrap_err(), "Invalid file save request");
        }
        let payload = "x".repeat(PAGE_SOURCE_URL_LIMIT);
        for long in [
            format!("data:text/plain,{payload}"),
            format!(" \u{1}DaTa:,{payload}"),
            format!("da\tta:,{payload}"),
            format!("\nblob:https://x/{payload}"),
        ] {
            assert_eq!(
                save_request(&json!({"url": long, "mode": "download"})).unwrap_err(),
                "Invalid file save request",
                "{:?}",
                &long[..8]
            );
        }
        for bad in [
            "file:///etc/passwd",
            "https://user:pw@example.com/a",
            "ftp://example.com/a",
        ] {
            assert_eq!(
                save_request(&json!({"url":bad,"mode":"download"})).unwrap_err(),
                "Unsupported file source"
            );
        }
    }

    #[test]
    fn image_reads_reject_local_destinations() {
        assert!(checked_image_url("https://example.com/a.png").is_ok());
        assert!(checked_image_url("http://93.184.216.34/a.png").is_ok());
        assert!(checked_image_url("http://[64:ff9b::808:808]/a.png").is_ok());
        assert!(checked_image_url("http://[2606:4700::1111]/a.png").is_ok());
        for bad in [
            "data:image/png,x",
            "https://u:p@example.com/a",
            "blob:https://x/y",
            "nope",
            "http://localhost:8080/x",
            "http://app.localhost./x",
            "http://127.0.0.1/x",
            "http://[::1]/x",
            "http://10.0.0.2/x",
            "http://192.168.1.1/x",
            "http://172.16.0.1/x",
            "http://169.254.169.254/x",
            "http://0.0.0.0/x",
            "http://[fd00::1]/x",
            "http://[fe80::1]/x",
            "http://[::ffff:127.0.0.1]/x",
            "http://100.64.0.1/x",
            "http://[::127.0.0.1]/x",
            "http://[::10.0.0.1]/x",
            "http://[64:ff9b::7f00:1]/x",
            "http://[64:ff9b::c0a8:101]/x",
            "http://[64:ff9b:1::808:808]/x",
            "http://[2002:c0a8:101::1]/x",
        ] {
            assert_eq!(
                checked_image_url(bad).unwrap_err(),
                "Invalid image URL",
                "{bad}"
            );
        }
    }

    #[test]
    fn image_reads_fail_closed_on_names_that_do_not_resolve_to_public_addresses() {
        let url = reqwest::Url::parse("http://localtest.invalid/x").unwrap();
        assert!(tauri::async_runtime::block_on(pinned_client(&url)).is_err());
        assert!(local_ip("127.0.0.1".parse().unwrap()));
        assert!(!local_ip("8.8.8.8".parse().unwrap()));
    }

    use crate::document_owner::{navigate, Lifetime};

    #[test]
    fn download_reservations_keep_their_exclusive_handle() {
        tauri::async_runtime::block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let lifetime = Lifetime::default();
            let document = Document::unbound(&lifetime);
            let mut first = Target::reserve(dir.path(), "a.txt").unwrap();
            let second = Target::reserve(dir.path(), "a.txt").unwrap();
            assert_eq!(first.destination.file_name().unwrap(), "a.txt");
            assert_eq!(second.destination.file_name().unwrap(), "a (1).txt");
            first.write(b"one".to_vec()).await.unwrap();
            let path = first.commit(None, &document).await.unwrap().unwrap();
            assert_eq!(std::fs::read(path).unwrap(), b"one");
            second.discard().await.unwrap();
            assert!(!dir.path().join("a (1).txt").exists());
        });
    }

    #[cfg(unix)]
    #[test]
    fn replaced_entries_are_never_committed_moved_or_removed() {
        tauri::async_runtime::block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let lifetime = Lifetime::default();
            let document = Document::unbound(&lifetime);
            // Download mode: the reserved name now holds another file.
            let mut reserved = Target::reserve(dir.path(), "a.txt").unwrap();
            reserved.write(b"mine".to_vec()).await.unwrap();
            std::fs::remove_file(&reserved.written).unwrap();
            std::fs::write(&reserved.written, b"other").unwrap();
            assert!(reserved.commit(None, &document).await.is_err());
            assert_eq!(std::fs::read(dir.path().join("a.txt")).unwrap(), b"other");
            // Save-as: the partial was swapped; neither the chosen file nor the
            // planted entry is replaced, moved or removed.
            let chosen = dir.path().join("report.pdf");
            std::fs::write(&chosen, b"old").unwrap();
            let mut partial = Target::partial(chosen.clone()).unwrap();
            partial.write(b"new".to_vec()).await.unwrap();
            let written = partial.written.clone();
            std::fs::remove_file(&written).unwrap();
            std::fs::write(&written, b"planted").unwrap();
            assert!(partial.commit(None, &document).await.is_err());
            assert_eq!(std::fs::read(&chosen).unwrap(), b"old");
            assert_eq!(std::fs::read(&written).unwrap(), b"planted");
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 3);
        });
    }

    #[cfg(unix)]
    #[test]
    fn exclusive_staging_never_replaces_an_existing_entry() {
        let dir = tempfile::tempdir().unwrap();
        let (from, to) = (dir.path().join("from"), dir.path().join("to"));
        std::fs::write(&from, b"a").unwrap();
        std::fs::write(&to, b"b").unwrap();
        assert_eq!(
            rename_exclusive(&from, &to).unwrap_err().kind(),
            std::io::ErrorKind::AlreadyExists
        );
        assert_eq!(std::fs::read(&to).unwrap(), b"b");
        std::fs::remove_file(&to).unwrap();
        if rename_exclusive(&from, &to).unwrap() == Staged::Linked {
            std::fs::remove_file(&from).unwrap();
        }
        assert!(!from.exists());
        assert_eq!(std::fs::read(&to).unwrap(), b"a");
    }

    #[test]
    fn save_as_partials_move_only_when_complete_and_vanish_on_cancel() {
        tauri::async_runtime::block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let lifetime = Lifetime::default();
            let document = Document::unbound(&lifetime);
            let chosen = dir.path().join("report.pdf");
            std::fs::write(&chosen, b"old").unwrap();
            let mut target = Target::partial(chosen.clone()).unwrap();
            target.write(b"new".to_vec()).await.unwrap();
            assert_eq!(std::fs::read(&chosen).unwrap(), b"old");
            target.commit(None, &document).await.unwrap().unwrap();
            assert_eq!(std::fs::read(&chosen).unwrap(), b"new");
            let cancelled = Target::partial(chosen.clone()).unwrap();
            let partial = cancelled.written.clone();
            cancelled.discard().await.unwrap();
            assert!(!partial.exists());
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        });
    }

    /// Accepts writes and reports their failure only when flushed.
    struct LateFailure(std::fs::File);
    impl std::io::Write for LateFailure {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Err(std::io::Error::other("deferred write failed"))
        }
    }
    impl Sink for LateFailure {
        fn file(&self) -> &std::fs::File {
            &self.0
        }
    }

    #[test]
    fn a_late_write_failure_never_replaces_the_chosen_file() {
        tauri::async_runtime::block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let lifetime = Lifetime::default();
            let chosen = dir.path().join("report.pdf");
            std::fs::write(&chosen, b"old").unwrap();
            let written = private_beside(&chosen);
            let file = create_exclusive(&written).unwrap();
            let mut target =
                Target::open(chosen.clone(), written.clone(), LateFailure(file)).unwrap();
            target.write(b"truncated".to_vec()).await.unwrap();
            let error = target
                .commit(None, &Document::unbound(&lifetime))
                .await
                .unwrap_err();
            assert_eq!(error, "deferred write failed");
            assert_eq!(std::fs::read(&chosen).unwrap(), b"old");
            assert!(!written.exists());
        });
    }

    #[test]
    fn navigation_before_commit_cancels_and_removes_the_partial_file() {
        tauri::async_runtime::block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let lifetime = Lifetime::default();
            let document = Document::unbound(&lifetime);
            let mut target = Target::reserve(dir.path(), "a.bin").unwrap();
            target.write(b"x".to_vec()).await.unwrap();
            navigate(&lifetime);
            assert_eq!(target.commit(None, &document).await.unwrap(), None);
            assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
        });
    }

    fn page_transfer(lifetime: &Lifetime, target: Target, owner: &str) -> PageTransfer {
        PageTransfer {
            document_id: owner.into(),
            document: Some(Document::unbound(lifetime)),
            target: Some(target),
            received: 0,
            finished: tokio::sync::watch::channel(false).0,
            touched: tokio::time::Instant::now(),
        }
    }

    #[test]
    fn navigation_cancels_page_transfers_and_removes_the_partial_file() {
        tauri::async_runtime::block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let lifetime = Lifetime::default();
            let transfers = Transfers::default();
            let target = Target::reserve(dir.path(), "a.bin").unwrap();
            let partial = target.written.clone();
            let slot = transfers.reserve("d").unwrap();
            let id = transfers.insert(slot, page_transfer(&lifetime, target, "d"));
            assert_eq!(id.len(), 32);
            transfers.chunk(&id, "d", b"x").await.unwrap();
            assert_eq!(
                transfers.chunk(&id, "other", b"x").await.unwrap_err(),
                OWNER_REJECTED
            );
            navigate(&lifetime);
            assert_eq!(
                transfers.chunk(&id, "d", b"x").await.unwrap_err(),
                OWNER_REJECTED
            );
            tokio::time::timeout(
                Duration::from_secs(1),
                transfers.watch(&id, Duration::from_secs(60)),
            )
            .await
            .expect("navigation cancels without waiting for the idle timeout");
            assert!(transfers.get(&id).is_none());
            assert!(!partial.exists());
        });
    }

    #[test]
    fn page_transfers_are_capped_per_document_before_any_destination_opens() {
        let lifetime = Lifetime::default();
        let dir = tempfile::tempdir().unwrap();
        let transfers = Transfers::default();
        let mut slots: Vec<_> = (0..PAGE_TRANSFERS_PER_DOCUMENT)
            .map(|_| transfers.reserve("d").unwrap())
            .collect();
        assert!(transfers.reserve("d").is_none());
        assert!(transfers.reserve("e").is_some());
        // An opened transfer keeps counting; a cancelled opening frees its slot.
        let target = Target::reserve(dir.path(), "a.bin").unwrap();
        transfers.insert(slots.pop().unwrap(), page_transfer(&lifetime, target, "d"));
        assert!(transfers.reserve("d").is_none());
        slots.pop();
        assert!(transfers.reserve("d").is_some());
    }

    #[test]
    fn oversized_or_failed_chunks_end_the_transfer_and_remove_the_partial_file() {
        tauri::async_runtime::block_on(async {
            let dir = tempfile::tempdir().unwrap();
            let lifetime = Lifetime::default();
            let transfers = Transfers::default();
            let target = Target::reserve(dir.path(), "a.bin").unwrap();
            let partial = target.written.clone();
            let slot = transfers.reserve("d").unwrap();
            let id = transfers.insert(slot, page_transfer(&lifetime, target, "d"));
            transfers.get(&id).unwrap().lock().await.received = PAGE_TRANSFER_LIMIT;
            assert_eq!(
                transfers.chunk(&id, "d", b"x").await.unwrap_err(),
                "File exceeds the save limit"
            );
            assert!(transfers.get(&id).is_none());
            assert!(!partial.exists());
            // A transfer whose write fails is gone: nothing is left to commit.
            let slot = transfers.reserve("d").unwrap();
            let mut broken = page_transfer(
                &lifetime,
                Target::reserve(dir.path(), "b.bin").unwrap(),
                "d",
            );
            let target = broken.target.take().unwrap();
            let id = transfers.insert(slot, broken);
            assert_eq!(
                transfers.chunk(&id, "d", b"x").await.unwrap_err(),
                INTERRUPTED
            );
            assert!(transfers.get(&id).is_none());
            assert!(transfers.finish(&id, "d").await.is_err());
            target.discard().await.unwrap();
        });
    }

    #[test]
    fn disposition_names_follow_rfc_6266() {
        let name = |h| disposition_name(Some(h));
        assert_eq!(
            name("attachment; filename=\"r.pdf\"").as_deref(),
            Some("r.pdf")
        );
        assert_eq!(
            name("attachment; FILENAME=\"a;b.pdf\"; size=3").as_deref(),
            Some("a;b.pdf")
        );
        assert_eq!(
            name("attachment; filename=plain.txt").as_deref(),
            Some("plain.txt")
        );
        assert_eq!(
            name("attachment; filename=\"x.bin\"; filename*=UTF-8''%E2%82%AC.txt").as_deref(),
            Some("€.txt")
        );
        assert_eq!(name("inline"), None);
        assert_eq!(
            url_name(&reqwest::Url::parse("https://x/a/b%20c.png").unwrap()).as_deref(),
            Some("b c.png")
        );
    }
}
