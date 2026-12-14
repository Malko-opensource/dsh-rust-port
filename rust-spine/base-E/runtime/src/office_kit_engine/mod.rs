//! Offline Windows Kit adapter. Only the packaged, architecture-matched native
//! helper receives authorized bytes. It inherits the host token and Job restrictions.
mod contract;
mod fonts;
mod pdf;
mod preflight;
mod process;

use crate::{
    digest,
    file_version::FileVersion,
    office_preview::{CancelCheck, KitFailure, KitRenderer},
    wire::WireText,
};
use serde::Deserialize;
use std::{
    fs,
    io::{Read, Write},
    path::{Path, PathBuf},
    sync::Mutex,
    time::{Duration, Instant},
};

type Result<T> = std::result::Result<T, KitFailure>;
fn error(code: &str) -> KitFailure {
    KitFailure::Code(code.to_owned())
}
fn js_space(c: char) -> bool {
    (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}'
}

#[derive(Clone, Deserialize, Debug)]
#[serde(default, rename_all = "camelCase")]
pub struct EngineOptions {
    pub timeout_ms: u64,
    pub max_input_bytes: u64,
    pub max_output_bytes: u64,
    pub max_image_resolution: u64,
    pub max_archive_entries: u64,
    pub max_uncompressed_bytes: u64,
    pub max_font_files: u64,
    pub max_font_file_bytes: u64,
    pub max_loaded_font_bytes: u64,
    pub font_directories: Option<Vec<PathBuf>>,
    pub font_fallbacks: Option<Vec<Vec<String>>>,
}
impl Default for EngineOptions {
    fn default() -> Self {
        Self {
            timeout_ms: contract::TIMEOUT_MS,
            max_input_bytes: contract::MAX_INPUT_BYTES,
            max_output_bytes: contract::MAX_OUTPUT_BYTES,
            max_image_resolution: contract::MAX_IMAGE_RESOLUTION,
            max_archive_entries: contract::MAX_ARCHIVE_ENTRIES,
            max_uncompressed_bytes: contract::MAX_UNCOMPRESSED_BYTES,
            max_font_files: contract::MAX_FONT_FILES,
            max_font_file_bytes: contract::MAX_FONT_FILE_BYTES,
            max_loaded_font_bytes: contract::MAX_LOADED_FONT_BYTES,
            font_directories: None,
            font_fallbacks: None,
        }
    }
}
impl EngineOptions {
    fn validate(&self) -> Result<()> {
        if [
            self.timeout_ms,
            self.max_input_bytes,
            self.max_output_bytes,
            self.max_image_resolution,
            self.max_archive_entries,
            self.max_uncompressed_bytes,
            self.max_font_files,
            self.max_font_file_bytes,
            self.max_loaded_font_bytes,
        ]
        .iter()
        .any(|v| *v == 0 || *v >= (1 << 53))
            || self.timeout_ms > i32::MAX as u64
            || self.max_image_resolution > i32::MAX as u64
            || self
                .font_directories
                .as_ref()
                .is_some_and(|dirs| dirs.iter().any(|d| !d.is_absolute()))
            || self.font_fallbacks.as_ref().is_some_and(|groups| {
                groups
                    .iter()
                    .any(|g| g.len() < 2 || g.iter().any(|f| f.trim_matches(js_space).is_empty()))
            })
        {
            return Err(KitFailure::InvalidArgument);
        }
        Ok(())
    }
}
struct Budget<'a> {
    until: Instant,
    cancelled: &'a CancelCheck<'a>,
}
impl Budget<'_> {
    fn check(&self) -> Result<()> {
        if (self.cancelled)() {
            Err(KitFailure::Other)
        } else if Instant::now() >= self.until {
            Err(error("timeout"))
        } else {
            Ok(())
        }
    }
}
struct Installation {
    executable: PathBuf,
    directory: PathBuf,
    version: FileVersion,
}
pub struct NativeKitRenderer {
    root: PathBuf,
    options: EngineOptions,
    installed: Mutex<Option<Installation>>,
    fonts: fonts::Cache,
}
impl NativeKitRenderer {
    /// The application supplies its own installed native package root, never a
    /// path from a preview or session. Missing installations are retried next time.
    pub fn new(engine_package_root: PathBuf, config: EngineOptions) -> Self {
        Self {
            root: engine_package_root,
            options: config,
            installed: Mutex::new(None),
            fonts: fonts::Cache::default(),
        }
    }
    fn paths(&self) -> Result<(PathBuf, PathBuf)> {
        let index = match (std::env::consts::OS, std::env::consts::ARCH) {
            ("windows", "x86_64") => 0,
            ("windows", "aarch64") => 1,
            _ => return Err(error("unavailable")),
        };
        let (name, exe_path, program, manifest_hash, exe_hash) = contract::TARGETS[index];
        if !self.root.is_absolute() {
            return Err(error("unavailable"));
        }
        let mut cache = self.installed.lock().unwrap();
        if let Some(i) = &*cache {
            if FileVersion::at(&i.executable).ok().flatten() == Some(i.version)
                && i.directory.is_dir()
            {
                return Ok((i.executable.clone(), i.directory.clone()));
            }
        }
        let root = dunce::canonicalize(&self.root).map_err(|_| error("unavailable"))?;
        let file = |p: &str| {
            let path = dunce::canonicalize(root.join(p)).map_err(|_| error("unavailable"))?;
            if !path.starts_with(&root) {
                return Err(error("unavailable"));
            }
            Ok(path)
        };
        let package: serde_json::Value = serde_json::from_slice(
            &fs::read(file("package.json")?).map_err(|_| error("unavailable"))?,
        )
        .map_err(|_| error("unavailable"))?;
        if package["name"] != name || package["version"] != contract::VERSION {
            return Err(error("unavailable"));
        }
        let manifest = fs::read(file("prebuilds.json")?).map_err(|_| error("unavailable"))?;
        if digest::hex_sha256(&manifest) != manifest_hash {
            return Err(error("unavailable"));
        }
        let executable = file(exe_path)?;
        let directory = file(program)?;
        let version = FileVersion::at(&executable)
            .ok()
            .flatten()
            .ok_or_else(|| error("unavailable"))?;
        let mut exe = fs::File::open(&executable).map_err(|_| error("unavailable"))?;
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        let mut buf = [0; 65536];
        loop {
            let n = exe.read(&mut buf).map_err(|_| error("unavailable"))?;
            if n == 0 {
                break;
            }
            hash.update(&buf[..n]);
        }
        if !directory.is_dir()
            || digest::hex(&hash.finalize()) != exe_hash
            || FileVersion::from_file(&exe).ok().flatten() != Some(version)
        {
            return Err(error("unavailable"));
        }
        *cache = Some(Installation {
            executable: executable.clone(),
            directory: directory.clone(),
            version,
        });
        Ok((executable, directory))
    }
}
fn bounded(path: &Path, limit: u64, role: &str, budget: &Budget<'_>) -> Result<Vec<u8>> {
    let failed = || {
        error(if role == "input" {
            "invalid-document"
        } else {
            "invalid-output"
        })
    };
    let mut opts = fs::File::options();
    opts.read(true);
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        opts.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        opts.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let mut f = opts.open(path).map_err(|_| KitFailure::Other)?;
    let before = FileVersion::from_file(&f)
        .map_err(|_| KitFailure::Other)?
        .ok_or_else(failed)?;
    if role == "input" && before.size == 0 {
        return Err(failed());
    }
    let overflow = || {
        error(if role == "input" {
            "input-too-large"
        } else {
            "output-too-large"
        })
    };
    if before.size > limit {
        return Err(overflow());
    }
    let mut data = Vec::new();
    let mut r = (&mut f).take(before.size);
    let mut buf = [0; 65536];
    loop {
        budget.check()?;
        let n = r.read(&mut buf).map_err(|_| KitFailure::Other)?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&buf[..n]);
    }
    if data.len() as u64 > limit {
        return Err(overflow());
    }
    if data.len() as u64 != before.size
        || FileVersion::from_file(&f).map_err(|_| KitFailure::Other)? != Some(before)
    {
        return Err(failed());
    }
    Ok(data)
}
impl KitRenderer for NativeKitRenderer {
    fn render(
        &self,
        input: &Path,
        output: &Path,
        cancelled: &CancelCheck<'_>,
    ) -> Result<Vec<WireText>> {
        if cancelled() {
            return Err(KitFailure::Other);
        }
        self.options.validate()?;
        let (exe, directory) = self.paths()?;
        if !input.is_absolute() || !output.is_absolute() || input == output {
            return Err(KitFailure::InvalidArgument);
        }
        let format = input
            .extension()
            .and_then(|s| s.to_str())
            .map(str::to_ascii_lowercase)
            .ok_or_else(|| error("unsupported-format"))?;
        let budget = Budget {
            until: Instant::now() + Duration::from_millis(self.options.timeout_ms),
            cancelled,
        };
        // Reserve an exclusive caller-owned output. Native writes exclusively in
        // scratch; only validated bytes can reach the caller.
        let mut destination = fs::File::options()
            .write(true)
            .create_new(true)
            .open(output)
            .map_err(|_| error("failed"))?;
        let result = (|| {
            let bytes = bounded(input, self.options.max_input_bytes, "input", &budget)?;
            let scratch = tempfile::Builder::new()
                .prefix("libreoffice-kit-")
                .tempdir()
                .map_err(|_| error("failed"))?;
            let document = preflight::inspect(&bytes, &format, &self.options, &budget)?;
            let fonts = fonts::prepare(
                &self.fonts,
                &document,
                &self.options,
                &scratch.path().join("fonts"),
                &budget,
            )?;
            let profile = scratch.path().join("profile");
            let user = profile.join("user");
            fs::create_dir_all(&user).map_err(|_| error("failed"))?;
            fs::write(
                user.join("registrymodifications.xcu"),
                fonts::profile_xml(&fonts.substitutions),
            )
            .map_err(|_| error("failed"))?;
            let generated = scratch.path().join("output.pdf");
            let operation = (|| {
                process::run_with_paths(
                    &self.root,
                    &process::Request {
                        executable: &exe,
                        directory: &directory,
                        format: &format,
                        source: &bytes,
                        output: &generated,
                        profile: &profile,
                        fonts: &fonts.files,
                        output_limit: self.options.max_output_bytes,
                        resolution: self.options.max_image_resolution,
                    },
                    &budget,
                )?;
                let pdf = bounded(&generated, self.options.max_output_bytes, "output", &budget)?;
                pdf::page_count(&pdf)?;
                fonts.validate(&budget)?;
                budget.check()?;
                destination.write_all(&pdf).map_err(|_| error("failed"))?;
                budget.check()?;
                Ok(fonts.missing)
            })();
            scratch.close().map_err(|_| error("failed"))?;
            operation
        })();
        drop(destination);
        if result.is_err() {
            fs::remove_file(output).map_err(|_| error("failed"))?;
        }
        result
    }
}

#[cfg(test)]
mod tests;
