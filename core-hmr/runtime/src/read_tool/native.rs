//! Local filesystem implementation of the read tool's host contract.
use super::{
    ExecutionDirectory, ReadTargetHost, ReadTool, ResolveOptions, TextChunks, TextReadHost,
};
use crate::{
    drag_resource::{LocalReadFs, open_regular},
    file_version::FileVersion,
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

fn probe(path: &Path) -> Call<Option<Info>, String> {
    let meta = match fs::metadata(path) {
        Ok(meta) => meta,
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
            ) =>
        {
            return Ok(None);
        }
        Err(error) => return Err(other(error)),
    };
    let (kind, version, size) = if meta.is_file() {
        let Some(version) = FileVersion::at(path).map_err(other)? else {
            return Ok(None);
        };
        (FileKind::V0, version.wire_version(), version.size)
    } else {
        let kind = if meta.is_dir() {
            FileKind::V1
        } else {
            FileKind::V2
        };
        // Non-files are rejected by the read tool before their version is used.
        (kind, WireText::from("non-file"), meta.len())
    };
    Ok(Some(Info {
        f_version: version.into(),
        f_type: kind,
        f_size: MaybeMissing::Present(
            WireNumber::from_finite(size as f64).expect("file size fits f64"),
        ),
    }))
}

async fn open_target(target: &Target) -> Call<File, String> {
    let path = target_path(target)?;
    tokio::task::spawn_blocking(move || open_regular(&path).map(File::from_std).map_err(other))
        .await
        .map_err(other)?
}

fn resolve_path(display: &Path, text: &WireText) -> Call<PathBuf, String> {
    use std::path::Component;
    match dunce::canonicalize(display) {
        Ok(path) => return Ok(path),
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) if error.kind() == io::ErrorKind::NotADirectory => {
            return Err(path_failure(
                "resolve",
                text,
                FsCode::V_FS_NOT_FOUND,
                "a parent path segment is not a directory",
            ));
        }
        Err(error) => return Err(other(error)),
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
                if !fs::metadata(&real).map_err(other)?.is_dir() {
                    return Err(path_failure(
                        "resolve",
                        text,
                        FsCode::V_FS_NOT_FOUND,
                        "a parent path segment is not a directory",
                    ));
                }
                return Ok(real.join(suffix));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) if error.kind() == io::ErrorKind::NotADirectory => {
                return Err(path_failure(
                    "resolve",
                    text,
                    FsCode::V_FS_NOT_FOUND,
                    "a parent path segment is not a directory",
                ));
            }
            Err(error) => return Err(other(error)),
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
            let read = self.file.read(&mut buffer).await.map_err(other)?;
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
        let file = open_target(target).await?;
        Ok(Chunks {
            file,
            stop: self.stop.clone(),
            shutdown: self.shutdown.clone(),
            pending: Vec::new(),
            sample_left: 8192,
            first_text: true,
            display: target.f_displayPath.clone(),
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
        let file = open_target(target).await?;
        let size = file.metadata().await.map_err(other)?.len();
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
            let size = reader.read(&mut chunk).await.map_err(other)?;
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
