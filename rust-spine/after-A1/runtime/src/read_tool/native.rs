//! Local filesystem implementation of the read tool's host contract.
use super::{
    ExecutionDirectory, ReadTargetHost, ReadTool, ResolveOptions, TextChunks, TextReadHost,
};
use crate::{
    drag_resource::LocalReadFs,
    patch_tool::{Call, FsCode, FsIssue, HostError, Info, Target},
    wire::{MaybeMissing, WireNumber, WireText},
    wire_records::port_types_abcc7d84842f::N_8_T_FsInfo_f_type as FileKind,
    workspaces::{input_path, path_units},
};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use tokio::{fs::File, io::AsyncReadExt, sync::watch};

pub(crate) struct Host {
    pub cwd: WireText,
    pub home: PathBuf,
    pub stop: watch::Receiver<bool>,
    pub shutdown: watch::Receiver<bool>,
    pub image: Option<ImageRoute>,
}

fn other(error: impl ToString) -> HostError<String> {
    HostError::Other(error.to_string())
}

/// `fsErrorFromErrno(operation, displayPath, error)` over Node's message for
/// `syscall` on `path`: the fs-local classification the original tool reports.
fn classified(error: &io::Error, operation: &str, display: &Path, syscall: &str, path: &Path) -> HostError<String> {
    let issue = crate::plugins::fs::service::fs_error_from_errno(
        operation,
        &display.to_string_lossy(),
        error,
        syscall,
        &path.to_string_lossy(),
    );
    fs_issue(issue.code.as_str(), &issue.message)
}

/// An fs-local `FsError` as the read tool's filesystem issue.
fn fs_issue(code: &str, message: &str) -> HostError<String> {
    let code = serde_json::from_value::<FsCode>(serde_json::Value::from(code))
        .expect("fs-local codes are FsErrorCode members");
    FsIssue::new(code, WireText::from(message)).into()
}

fn errno(error: &io::Error) -> &'static str {
    crate::plugins::fs::service::errno_code(error).unwrap_or("UNKNOWN")
}

fn check(stop: &watch::Receiver<bool>, shutdown: &watch::Receiver<bool>) -> Call<(), String> {
    if *stop.borrow() || *shutdown.borrow() {
        return Err(other("tool call aborted"));
    }
    Ok(())
}

impl ExecutionDirectory for Host {
    type Error = String;
    type Agent = WireText;
    type Signal = watch::Receiver<bool>;

    fn agent(&self) -> Option<&WireText> {
        Some(&self.cwd)
    }

    fn signal(&self) -> Option<&Self::Signal> {
        Some(&self.stop)
    }

    async fn ensure_directory(
        &self,
        cwd: &WireText,
        _: Option<&Self::Signal>,
    ) -> Call<WireText, String> {
        check(&self.stop, &self.shutdown)?;
        Ok(cwd.clone())
    }
}

impl ReadTargetHost for Host {
    async fn resolve(
        &self,
        requested: &WireText,
        options: ResolveOptions<'_, Self::Signal>,
    ) -> Call<Target, String> {
        check(&self.stop, &self.shutdown)?;
        let cwd = input_path(&options.cwd.as_ref().unwrap_or(&self.cwd).0).map_err(other)?;
        let requested = input_path(&requested.0).map_err(other)?;
        let fs = LocalReadFs {
            home: self.home.to_owned(),
        };
        tokio::task::spawn_blocking(move || {
            let display = fs.display(&cwd, &requested).map_err(other)?;
            let display_text = WireText(path_units(&display).map_err(other)?);
            let target = resolve_path(&display, &display_text)?;
            Ok(Target {
                f_targetKey: WireText(path_units(&target).map_err(other)?).into(),
                f_displayPath: display_text,
            })
        })
        .await
        .map_err(other)?
    }

    async fn stat(&self, target: &Target, _: Option<&Self::Signal>) -> Call<Option<Info>, String> {
        check(&self.stop, &self.shutdown)?;
        let path = target_path(target)?;
        tokio::task::spawn_blocking(move || probe(&path))
            .await
            .map_err(other)?
    }

    fn observation_binding(&self) -> Option<crate::fs_observation::Binding<'_>> {
        None
    }
}

/// fs-local `probe(targetKey)`: type, version and size come from ONE `stat`
/// (no open), and every failure except an absent path is classified with
/// `fsErrorFromErrno('stat', ...)`. A file the process cannot read still
/// probes; the read that follows reports `FS_PERMISSION_DENIED`.
fn probe(path: &Path) -> Call<Option<Info>, String> {
    use crate::plugins::fs::service::FileType;
    let info = match crate::plugins::fs::local::probe_path(path) {
        Ok(Some(info)) => info,
        Ok(None) => return Ok(None),
        Err(error) => return Err(fs_issue(error.code.as_str(), &error.message)),
    };
    let kind = match info.file_type {
        FileType::File => FileKind::V0,
        FileType::Directory => FileKind::V1,
        FileType::Other => FileKind::V2,
    };
    Ok(Some(Info {
        f_version: WireText::from(info.version.as_str()).into(),
        f_type: kind,
        f_size: MaybeMissing::Present(
            WireNumber::from_finite(info.size as f64).expect("file size fits f64"),
        ),
    }))
}

/// The file of a target, classified like fs-local's `open`/`stat` failures.
async fn open_target(target: &Target) -> Call<(File, PathBuf), String> {
    let path = target_path(target)?;
    let display = target.f_displayPath.clone();
    tokio::task::spawn_blocking(move || {
        let shown = PathBuf::from(String::from_utf16_lossy(&display.0));
        let mut open = fs::File::options();
        open.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            open.custom_flags(libc::O_NONBLOCK);
        }
        let file = open
            .open(&path)
            .map_err(|error| classified(&error, "read", &shown, "open", &path))?;
        let meta = file
            .metadata()
            .map_err(|error| classified(&error, "read", &shown, "fstat", &path))?;
        if !meta.is_file() {
            return Err(path_failure("read", &display, FsCode::V_FS_NOT_REGULAR_FILE, "not a regular file"));
        }
        Ok((File::from_std(file), path))
    })
    .await
    .map_err(other)?
}

fn read_failure(error: &io::Error, display: &WireText, key: &Path) -> HostError<String> {
    let shown = PathBuf::from(String::from_utf16_lossy(&display.0));
    classified(error, "read", &shown, "read", key)
}

fn resolve_path(display: &Path, text: &WireText) -> Call<PathBuf, String> {
    resolve_path_with(display, text, cfg!(windows), |path| fs::metadata(path))
}

/// fs-local `resolveLocalTarget` past `resolveDisplayPath`. `windows` selects
/// the original's Windows-only ancestor `stat` (realpath of a regular file
/// succeeds there); its ENOENT continues the walk to the next ancestor, as
/// the original's catch does. POSIX never stats the ancestor.
fn resolve_path_with(
    display: &Path,
    text: &WireText,
    windows: bool,
    stat: impl Fn(&Path) -> io::Result<fs::Metadata>,
) -> Call<PathBuf, String> {
    use std::path::Component;
    match dunce::canonicalize(display) {
        Ok(path) => return Ok(path),
        Err(error) if errno(&error) == "ENOENT" => {}
        Err(error) if errno(&error) == "ENOTDIR" => {
            return Err(path_failure(
                "resolve",
                text,
                FsCode::V_FS_NOT_FOUND,
                "a parent path segment is not a directory",
            ));
        }
        Err(error) => return Err(classified(&error, "resolve", display, "realpath", display)),
    }
    for ancestor in display.ancestors().skip(1) {
        match dunce::canonicalize(ancestor) {
            Ok(real) => {
                let suffix = display
                    .strip_prefix(ancestor)
                    .expect("ancestor came from display path");
                if suffix.components().any(|part| part == Component::ParentDir) {
                    return Err(path_failure(
                        "resolve",
                        text,
                        FsCode::V_FS_NOT_FOUND,
                        "parent traversal crosses a missing directory",
                    ));
                }
                if windows {
                    match stat(&real) {
                        Ok(meta) if meta.is_dir() => {}
                        Ok(_) => {
                            return Err(path_failure(
                                "resolve",
                                text,
                                FsCode::V_FS_NOT_FOUND,
                                "a parent path segment is not a directory",
                            ))
                        }
                        Err(error) if errno(&error) == "ENOENT" => continue,
                        Err(error) => return Err(classified(&error, "resolve", display, "stat", &real)),
                    }
                }
                return Ok(real.join(suffix));
            }
            Err(error) if errno(&error) == "ENOENT" => {}
            Err(error) => return Err(classified(&error, "resolve", display, "realpath", ancestor)),
        }
    }
    Ok(display.to_owned())
}

fn target_path(target: &Target) -> Call<PathBuf, String> {
    input_path(&target.f_targetKey.value().0).map_err(other)
}

pub(crate) struct Chunks {
    file: File,
    stop: watch::Receiver<bool>,
    shutdown: watch::Receiver<bool>,
    pending: Vec<u8>,
    sample_left: usize,
    first_text: bool,
    display: WireText,
    key: PathBuf,
}

fn path_failure(operation: &str, path: &WireText, code: FsCode, reason: &str) -> HostError<String> {
    let mut text: Vec<u16> = format!("cannot {operation} \"").encode_utf16().collect();
    text.extend_from_slice(&path.0);
    text.extend("\": ".encode_utf16());
    text.extend(reason.encode_utf16());
    FsIssue::new(code, WireText(text)).into()
}

impl TextChunks for Chunks {
    type Error = String;

    async fn next_chunk(&mut self) -> Call<Option<WireText>, String> {
        let mut buffer = [0u8; 64 * 1024];
        loop {
            check(&self.stop, &self.shutdown)?;
            let read = self
                .file
                .read(&mut buffer)
                .await
                .map_err(|error| read_failure(&error, &self.display, &self.key))?;
            if read == 0 {
                if self.pending.is_empty() {
                    return Ok(None);
                }
                return Err(path_failure(
                    "read",
                    &self.display,
                    FsCode::V_FS_NOT_TEXT,
                    "invalid UTF-8 text",
                ));
            }
            let sample = read.min(self.sample_left);
            if buffer[..sample].contains(&0) {
                return Err(path_failure(
                    "read",
                    &self.display,
                    FsCode::V_FS_NOT_TEXT,
                    "binary file",
                ));
            }
            self.sample_left -= sample;
            let mut bytes = std::mem::take(&mut self.pending);
            bytes.extend_from_slice(&buffer[..read]);
            let valid = match std::str::from_utf8(&bytes) {
                Ok(valid) => valid,
                Err(error) if error.error_len().is_none() => {
                    let (valid, tail) = bytes.split_at(error.valid_up_to());
                    self.pending.extend_from_slice(tail);
                    std::str::from_utf8(valid).expect("UTF-8 validator returned a valid prefix")
                }
                Err(_) => {
                    return Err(path_failure(
                        "read",
                        &self.display,
                        FsCode::V_FS_NOT_TEXT,
                        "invalid UTF-8 text",
                    ));
                }
            };
            let valid = if self.first_text && !valid.is_empty() {
                self.first_text = false;
                valid.strip_prefix('\u{feff}').unwrap_or(valid)
            } else {
                valid
            };
            let text: Vec<u16> = valid.encode_utf16().collect();
            if !text.is_empty() {
                return Ok(Some(WireText(text)));
            }
        }
    }
}

impl TextReadHost for Host {
    type Chunks<'a>
        = Chunks
    where
        Self: 'a;

    async fn stream_text<'a>(
        &'a self,
        target: &'a Target,
        _: Option<&'a Self::Signal>,
    ) -> Call<Chunks, String> {
        check(&self.stop, &self.shutdown)?;
        let (file, key) = open_target(target).await?;
        Ok(Chunks {
            file,
            stop: self.stop.clone(),
            shutdown: self.shutdown.clone(),
            pending: Vec::new(),
            sample_left: 8192,
            first_text: true,
            display: target.f_displayPath.clone(),
            key,
        })
    }

    async fn read_text(
        &self,
        target: &Target,
        signal: Option<&Self::Signal>,
    ) -> Call<WireText, String> {
        let mut chunks = self.stream_text(target, signal).await?;
        let mut text = Vec::new();
        while let Some(chunk) = chunks.next_chunk().await? {
            text.extend(chunk.0);
        }
        Ok(WireText(text))
    }

    fn process_path(&self, target: &Target) -> Call<WireText, String> {
        check(&self.stop, &self.shutdown)?;
        Ok(target.f_targetKey.value().clone())
    }
}

pub(crate) fn configure(config: &serde_json::Value) -> Result<Option<ReadTool>, String> {
    let mut tool = ReadTool::default();
    for (name, limit) in [
        ("readLimit", &mut tool.caps.f_limit),
        ("readMaxLineLength", &mut tool.caps.f_maxLineLength),
        ("readMaxBytes", &mut tool.caps.f_maxBytes),
        ("readStreamMinSize", &mut tool.caps.f_streamMinSize),
    ] {
        if let Some(value) = config.get(name) {
            *limit = value
                .as_f64()
                .filter(|n| n.fract() == 0.0 && *n >= 1.0)
                .and_then(WireNumber::from_finite)
                .ok_or_else(|| format!("tool-fs: {name} must be a positive integer"))?;
        }
    }
    let enabled = config
        .get("read")
        .map(|value| value.as_bool().ok_or("tool-fs: read must be boolean"))
        .transpose()?
        .unwrap_or(true);
    Ok(enabled.then_some(tool))
}

/// The route captured for the current model attempt and its mounted store.
#[derive(Clone)]
pub(crate) struct ImageRoute {
    pub store: crate::attachment_store::LocalAttachments,
    pub provider: WireText,
    pub model: WireText,
    pub accepts_images: bool,
}

impl crate::read_image::AttachmentStore for ImageRoute {
    type Error = String;

    fn limits(&self) -> &crate::read_image::Limits {
        self.store.image_limits()
    }

    async fn save_image(
        &self,
        data: Vec<u8>,
        media: crate::read_image::MediaType,
        name: WireText,
    ) -> Result<crate::read_image::AttachmentRef, crate::read_image::SaveError<String>> {
        use crate::read_image::{AttachmentStore, SaveError};
        AttachmentStore::save_image(&self.store, data, media, name)
            .await
            .map_err(|error| match error {
                SaveError::Native(error) => SaveError::Native(error),
                SaveError::Other(error) => SaveError::Other(format!("{error:?}")),
            })
    }
}

impl crate::read_image::ModelRegistry<watch::Receiver<bool>> for ImageRoute {
    type Error = String;

    async fn resolve_input_modalities(
        &self,
        provider: &WireText,
        model: &WireText,
        signal: Option<&watch::Receiver<bool>>,
    ) -> Call<Option<Vec<WireText>>, String> {
        if signal.is_some_and(|signal| *signal.borrow()) {
            return Err(other("tool call aborted"));
        }
        if provider != &self.provider || model != &self.model {
            return Ok(None);
        }
        let mut modalities = vec!["text".into()];
        if self.accepts_images {
            modalities.push("image".into());
        }
        Ok(Some(modalities))
    }
}

impl crate::read_image::ImageHost for Host {
    type Store = ImageRoute;
    type Models = ImageRoute;

    fn attachments(&self) -> Option<&ImageRoute> {
        self.image.as_ref()
    }

    fn models(&self) -> Option<&ImageRoute> {
        self.image.as_ref()
    }

    fn request_route<'a>(&'a self, _: &'a WireText) -> crate::read_image::Route<'a> {
        self.image
            .as_ref()
            .map(|image| crate::read_image::Route {
                provider: Some(&image.provider),
                model: Some(&image.model),
            })
            .unwrap_or_default()
    }

    fn agent_route<'a>(&'a self, _: &'a WireText) -> crate::read_image::Route<'a> {
        crate::read_image::Route::default()
    }

    async fn read_bytes(
        &self,
        target: &Target,
        _: Option<&Self::Signal>,
        cap: f64,
    ) -> Call<Vec<u8>, String> {
        check(&self.stop, &self.shutdown)?;
        let (file, key) = open_target(target).await?;
        let size = file
            .metadata()
            .await
            .map_err(|error| classified(&error, "read", &PathBuf::from(String::from_utf16_lossy(&target.f_displayPath.0)), "fstat", &key))?
            .len();
        if size as f64 > cap {
            return Err(path_failure(
                "read",
                &target.f_displayPath,
                FsCode::V_FS_TOO_LARGE,
                &format!(
                    "{size} bytes exceeds the {}-byte limit",
                    crate::scalar_ops::number_text(cap)
                ),
            ));
        }

        let ceiling = (cap as u64).saturating_add(1);
        let mut data = Vec::new();
        let mut reader = file.take(ceiling);
        let mut chunk = [0u8; 64 * 1024];
        loop {
            check(&self.stop, &self.shutdown)?;
            let size = reader
                .read(&mut chunk)
                .await
                .map_err(|error| read_failure(&error, &target.f_displayPath, &key))?;
            if size == 0 {
                return Ok(data);
            }
            if (data.len() + size) as f64 > cap {
                return Err(path_failure(
                    "read",
                    &target.f_displayPath,
                    FsCode::V_FS_TOO_LARGE,
                    &format!(
                        "content exceeds the {}-byte limit",
                        crate::scalar_ops::number_text(cap)
                    ),
                ));
            }
            data.extend_from_slice(&chunk[..size]);
        }
    }

    fn process_path(&self, target: &Target) -> Call<WireText, String> {
        TextReadHost::process_path(self, target)
    }
}

#[cfg(test)]
mod resolve_tests {
    use super::*;

    /// fsio.ts resolveLocalTarget: the ancestor `stat` runs only on Windows,
    /// and its ENOENT (the ancestor vanished after realpath) walks on to the
    /// next ancestor instead of failing.
    #[test]
    fn the_ancestor_stat_is_windows_only_and_enoent_walks_on() {
        let scratch = crate::plugins::fs::test_scratch();
        let dir = tempfile::Builder::new().prefix("resolve-walk-").tempdir_in(scratch).unwrap();
        let base = dunce::canonicalize(dir.path()).unwrap();
        std::fs::create_dir(base.join("a")).unwrap();
        let display = base.join("a").join("missing.txt");
        let text = WireText::from(display.to_string_lossy().as_ref());
        let posix = resolve_path_with(&display, &text, false, |path| panic!("POSIX stats {}", path.display()));
        assert_eq!(posix.ok(), Some(base.join("a").join("missing.txt")));
        let vanished = base.join("a");
        let walked = resolve_path_with(&display, &text, true, |path| {
            if path == vanished {
                // ENOENT (ERROR_FILE_NOT_FOUND on Windows).
                Err(io::Error::from_raw_os_error(2))
            } else {
                fs::metadata(path)
            }
        });
        assert_eq!(walked.ok(), Some(base.join("a").join("missing.txt")));
        let file = base.join("a").join("file");
        std::fs::write(&file, "x").unwrap();
        let through = resolve_path_with(&file.join("child"), &text, true, |_| fs::metadata(&file));
        assert!(matches!(through, Err(HostError::Filesystem(_))));
    }

    /// The probe stats the exact target path, not a lossy rendering of it.
    #[cfg(windows)]
    #[test]
    fn the_probe_stats_the_exact_windows_path() {
        use std::os::windows::ffi::OsStringExt;
        let scratch = crate::plugins::fs::test_scratch();
        let dir = tempfile::Builder::new().prefix("probe-units-").tempdir_in(scratch).unwrap();
        let mut units: Vec<u16> = dir.path().as_os_str().to_string_lossy().encode_utf16().collect();
        units.extend("\\lone-".encode_utf16());
        units.push(0xD800);
        let path = PathBuf::from(std::ffi::OsString::from_wide(&units));
        std::fs::write(&path, "abc").unwrap();
        let info = probe(&path).unwrap().expect("present");
        assert_eq!(info.f_type.wire_value(), "file");
    }
}

#[cfg(all(test, unix))]
mod errno_tests {
    //! Expected values recorded from the original fs-local
    //! (`resolveLocalTarget`, `probe`, `readWholeText`) under Node:
    //! dsh-rust-port-checks/core-fs/node/errno.mts.
    use super::*;

    fn issue(error: HostError<String>) -> (String, String) {
        match error {
            HostError::Filesystem(issue) => (
                issue.code.as_str().to_owned(),
                String::from_utf16_lossy(&issue.error.message.0),
            ),
            HostError::Other(other) => panic!("unclassified: {other}"),
        }
    }

    #[tokio::test]
    async fn host_failures_follow_fs_error_from_errno() {
        use std::os::unix::fs::{symlink, PermissionsExt};
        let scratch = crate::plugins::fs::test_scratch();
        let dir = tempfile::Builder::new().prefix("read-errno-").tempdir_in(scratch).unwrap();
        let dir = dunce::canonicalize(dir.path()).unwrap();
        symlink(dir.join("loop-b"), dir.join("loop-a")).unwrap();
        symlink(dir.join("loop-a"), dir.join("loop-b")).unwrap();
        std::fs::write(dir.join("locked.txt"), "x").unwrap();
        std::fs::set_permissions(dir.join("locked.txt"), fs::Permissions::from_mode(0)).unwrap();
        let (_stop_tx, stop) = watch::channel(false);
        let (_shutdown_tx, shutdown) = watch::channel(false);
        let base = dir.to_string_lossy().into_owned();
        let host = Host { cwd: WireText::from(base.as_str()), home: dir.clone(), stop, shutdown, image: None };
        let options = || ResolveOptions { cwd: None, signal: None };
        let shown = |name: &str| format!("{base}/{name}");

        let loop_a = host.resolve(&WireText::from("loop-a"), options()).await.err().map(issue);
        assert_eq!(
            loop_a,
            Some((
                "FS_IO_ERROR".into(),
                format!("cannot resolve \"{0}\": ELOOP: too many symbolic links encountered, realpath '{0}'", shown("loop-a"))
            ))
        );
        let child = host.resolve(&WireText::from("loop-a/child.txt"), options()).await.err().map(issue);
        assert_eq!(
            child,
            Some((
                "FS_IO_ERROR".into(),
                format!(
                    "cannot resolve \"{0}\": ELOOP: too many symbolic links encountered, realpath '{0}'",
                    shown("loop-a/child.txt")
                )
            ))
        );
        let target = Target {
            f_targetKey: WireText::from(shown("loop-a").as_str()).into(),
            f_displayPath: WireText::from(shown("loop-a").as_str()),
        };
        let probed = host.stat(&target, None).await.err().map(issue);
        assert_eq!(
            probed,
            Some((
                "FS_IO_ERROR".into(),
                format!("cannot stat \"{0}\": ELOOP: too many symbolic links encountered, stat '{0}'", shown("loop-a"))
            ))
        );
        // The read entry point probes the unreadable file with one stat (no
        // open), so the denial comes from the read itself.
        let (locked, info) = super::super::resolve_regular_read_target(&host, &WireText::from("locked.txt"))
            .await
            .map_err(issue)
            .unwrap();
        assert_eq!((info.f_type.wire_value(), String::from_utf16_lossy(&info.f_version.value().0).split(':').nth(2).map(str::to_owned)), ("file", Some("1".to_owned())));
        let denied = host.read_text(&locked, None).await.err().map(issue);
        assert_eq!(
            denied,
            Some(("FS_PERMISSION_DENIED".into(), format!("cannot read \"{}\": permission denied", shown("locked.txt"))))
        );
    }
}
