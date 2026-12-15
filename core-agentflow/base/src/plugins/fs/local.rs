//! `@deepseek-ai/dsh-fs-local` (packages/fs/fs-local): the host-filesystem
//! `FileSystem`. Realpath-derived target identity makes aliases share stale
//! guards; writes through a symlink update its target without replacing the
//! link; every write stages an owner-only file in a private sibling
//! directory and publishes it atomically.
//!
//! Design note (original 841f76d → Rust):
//! - `fsio.ts` and `index.ts` are merged here; `win32.ts` is [`win32`].
//! - The per-targetKey promise chain becomes a per-key mutex acquired in
//!   lexical key order, like `withLocks`.
//! - Node error messages (`ENOENT: no such file or directory, open '…'`) are
//!   rebuilt from the OS error, syscall and path.
//! - Watching uses chokidar in the original. The port has a Windows-only
//!   native watcher (`crate::local_watch`); on other hosts `watch` reports
//!   the watcher's error (known difference, see the area report).
use super::paths;
use super::service::*;
use crate::fs_patch::{self, PatchHunk};
use crate::plugin_host::registries::Signal;
use std::collections::HashMap;
use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

const BINARY_SAMPLE_BYTES: usize = 8192;
const STREAM_CHUNK_BYTES: usize = 64 * 1024;
const DIFF_BASIS_READ_CHUNK_BYTES: usize = 64 * 1024;
pub const DEFAULT_DIFF_BASIS_MAX_BYTES: f64 = 10.0 * 1024.0 * 1024.0;
/// `Math.min(buffer.constants.MAX_LENGTH, buffer.constants.MAX_STRING_LENGTH)` on 64-bit Node 24.
pub const MAX_DIFF_BASIS_BYTES: f64 = 536_870_888.0;

fn throw_if_aborted(signal: Option<&Signal>, verb: &str) -> Result<(), FsError> {
    if aborted(signal) {
        return Err(FsError::new(format!("{verb} aborted"), FsErrorCode::Aborted));
    }
    Ok(())
}

/// An OS failure with the Node syscall and path(s) it names.
#[derive(Debug)]
pub struct IoFailure {
    pub error: io::Error,
    pub syscall: &'static str,
    pub path: String,
    pub dest: Option<String>,
}

impl IoFailure {
    fn new(error: io::Error, syscall: &'static str, path: &str) -> Self {
        Self {
            error,
            syscall,
            path: path.to_owned(),
            dest: None,
        }
    }
    fn code(&self) -> &'static str {
        errno_code(&self.error).unwrap_or("UNKNOWN")
    }
    /// Node's `error.message`.
    pub fn message(&self) -> String {
        let base = node_error_message(&self.error, self.syscall, &self.path);
        match &self.dest {
            Some(dest) => format!("{base} -> '{dest}'"),
            None => base,
        }
    }
    fn is_permission(&self) -> bool {
        matches!(self.code(), "EACCES" | "EPERM")
    }
    fn is_missing(&self) -> bool {
        matches!(self.code(), "ENOENT" | "ENOTDIR")
    }
    fn classify(&self, operation: &str, display: &str) -> FsError {
        fs_error_from_errno_message(operation, display, &self.error, &self.message())
    }
}

/// `stat`/`lstat(path, { bigint: true })` reduced to the metadata and
/// `versionOf(stats)`, both from one source: the stat call on POSIX, one open
/// handle on Windows (identity, size and times are never mixed across a
/// replacement, and a failed handle query is an error, never a partial version).
/// `size` is the size inside `version` (`info.size` in the original), never a
/// second query's.
pub(super) fn stat_entry(path: &Path, follow: bool) -> io::Result<Stat> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = if follow { fs::metadata(path)? } else { fs::symlink_metadata(path)? };
        let mtime = i128::from(meta.mtime()) * 1_000_000_000 + i128::from(meta.mtime_nsec());
        let ctime = i128::from(meta.ctime()) * 1_000_000_000 + i128::from(meta.ctime_nsec());
        let size = meta.size();
        let version = format!("{}:{}:{}:{}:{}", meta.dev(), meta.ino(), size, mtime, ctime);
        Ok(Stat { meta, version, size })
    }
    #[cfg(windows)]
    {
        win32::stat_entry(path, follow)
    }
}

/// One [`stat_entry`] observation.
pub(super) struct Stat {
    pub meta: fs::Metadata,
    pub version: FsVersion,
    pub size: u64,
}

fn mode_of(meta: &fs::Metadata) -> u32 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o777
    }
    #[cfg(windows)]
    {
        // libuv: 0o666 writable or 0o444 read-only, plus 0o111 for directories.
        let base = if meta.permissions().readonly() { 0o444 } else { 0o666 };
        if meta.is_dir() {
            base | 0o111
        } else {
            base
        }
    }
}

fn file_type_of(meta: &fs::Metadata) -> FileType {
    if meta.is_file() {
        FileType::File
    } else if meta.is_dir() {
        FileType::Directory
    } else {
        FileType::Other
    }
}

/// Result of probing a path (`PathInfo`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathInfo {
    pub version: FsVersion,
    pub mode: u32,
    pub file_type: FileType,
    pub size: u64,
}

/// `PathLinkInfo`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathLinkInfo {
    pub version: FsVersion,
    pub mode: u32,
    pub path_type: PathType,
    pub size: u64,
}

/// `probe(absolutePath)`: follows symlinks; `None` when it or a parent segment is absent.
pub fn probe(path: &str) -> Result<Option<PathInfo>, FsError> {
    probe_path(Path::new(path))
}

/// [`probe`] of an exact host path (a Windows path may hold units no `&str`
/// spells); the path text appears only in the error message.
pub fn probe_path(path: &Path) -> Result<Option<PathInfo>, FsError> {
    match stat_entry(path, true) {
        Ok(Stat { meta, version, size }) => Ok(Some(PathInfo {
            version,
            mode: mode_of(&meta),
            file_type: file_type_of(&meta),
            size,
        })),
        Err(error) => {
            let path = &*path.to_string_lossy();
            let failure = IoFailure::new(error, "stat", path);
            if failure.is_missing() {
                Ok(None)
            } else {
                Err(failure.classify("stat", path))
            }
        }
    }
}

/// `probeNoFollow(absolutePath)`.
pub fn probe_no_follow(path: &str) -> Result<Option<PathLinkInfo>, FsError> {
    match stat_entry(Path::new(path), false) {
        Ok(Stat { meta, version, size }) => Ok(Some(PathLinkInfo {
            version,
            mode: mode_of(&meta),
            path_type: if meta.file_type().is_symlink() {
                PathType::Symlink
            } else {
                match file_type_of(&meta) {
                    FileType::File => PathType::File,
                    FileType::Directory => PathType::Directory,
                    FileType::Other => PathType::Other,
                }
            },
            size,
        })),
        Err(error) => {
            let failure = IoFailure::new(error, "lstat", path);
            if failure.is_missing() {
                Ok(None)
            } else {
                Err(failure.classify("stat", path))
            }
        }
    }
}

/// `expandHomePrefix(path)`.
pub fn expand_home_prefix(path: &str) -> String {
    if path == "~" || path.starts_with("~/") || (paths::WINDOWS && path.starts_with("~\\")) {
        return format!("{}{}", paths::homedir(), &path[1..]);
    }
    path.to_owned()
}

fn has_parent_segment(raw: &str) -> bool {
    raw.split(['/', '\\']).any(|segment| segment == "..")
}

/// `localDisplayPath(cwd, path)`.
pub fn local_display_path(cwd: &str, path: &str) -> String {
    if paths::WINDOWS {
        return paths::resolve(&[cwd, path]);
    }
    let absolute_cwd = if paths::is_absolute(cwd) {
        cwd.to_owned()
    } else {
        format!("{}{}{}", paths::process_cwd(), paths::sep(), cwd)
    };
    let raw = if paths::is_absolute(path) {
        path.to_owned()
    } else {
        format!("{absolute_cwd}{}{path}", paths::sep())
    };
    if has_parent_segment(&raw) {
        raw
    } else {
        paths::resolve(&[cwd, path])
    }
}

/// `realpath.native`.
fn realpath(path: &str) -> io::Result<String> {
    #[cfg(windows)]
    {
        dunce::canonicalize(path).map(|p| p.to_string_lossy().into_owned())
    }
    #[cfg(not(windows))]
    {
        fs::canonicalize(path).map(|p| p.to_string_lossy().into_owned())
    }
}

/// `resolveLocalTarget(cwd, path)`.
pub fn resolve_local_target(cwd: &str, path: &str) -> Result<FsTarget, FsError> {
    if js_trim(path).is_empty() {
        return Err(FsError::new(
            "file_path must be a non-empty string",
            FsErrorCode::NotFound,
        ));
    }
    let display_path = local_display_path(cwd, path);
    match realpath(&display_path) {
        Ok(key) => {
            return Ok(FsTarget {
                target_key: key,
                display_path,
            })
        }
        Err(error) => {
            let failure = IoFailure::new(error, "realpath", &display_path);
            if failure.code() == "ENOTDIR" {
                return Err(FsError::new(
                    format!("cannot resolve \"{display_path}\": a parent path segment is not a directory"),
                    FsErrorCode::NotFound,
                ));
            }
            if failure.code() != "ENOENT" {
                return Err(failure.classify("resolve", &display_path));
            }
        }
    }
    let mut missing = vec![paths::basename(&display_path)];
    let mut ancestor = paths::dirname(&display_path);
    loop {
        match realpath(&ancestor) {
            Ok(real_ancestor) => {
                if missing.iter().any(|segment| segment == "..") {
                    return Err(FsError::new(
                        format!("cannot resolve \"{display_path}\": parent traversal crosses a missing directory"),
                        FsErrorCode::NotFound,
                    ));
                }
                if paths::WINDOWS {
                    let is_dir = fs::metadata(&real_ancestor).map(|m| m.is_dir());
                    match is_dir {
                        Ok(true) => {}
                        Ok(false) => {
                            return Err(FsError::new(
                                format!("cannot resolve \"{display_path}\": a parent path segment is not a directory"),
                                FsErrorCode::NotFound,
                            ))
                        }
                        Err(error) => {
                            let failure = IoFailure::new(error, "stat", &real_ancestor);
                            if failure.code() != "ENOENT" {
                                return Err(failure.classify("resolve", &display_path));
                            }
                            // An ENOENT here continues the walk like the original's catch.
                            let parent = paths::dirname(&ancestor);
                            if parent == ancestor {
                                return Ok(FsTarget {
                                    target_key: display_path.clone(),
                                    display_path,
                                });
                            }
                            missing.insert(0, paths::basename(&ancestor));
                            ancestor = parent;
                            continue;
                        }
                    }
                }
                let mut parts: Vec<&str> = vec![real_ancestor.as_str()];
                parts.extend(missing.iter().map(String::as_str));
                return Ok(FsTarget {
                    target_key: paths::join(&parts),
                    display_path,
                });
            }
            Err(error) => {
                let failure = IoFailure::new(error, "realpath", &ancestor);
                if failure.code() != "ENOENT" {
                    return Err(failure.classify("resolve", &display_path));
                }
                let parent = paths::dirname(&ancestor);
                if parent == ancestor {
                    return Ok(FsTarget {
                        target_key: display_path.clone(),
                        display_path,
                    });
                }
                missing.insert(0, paths::basename(&ancestor));
                ancestor = parent;
            }
        }
    }
}

/// JavaScript `String.prototype.trim` (WhiteSpace and LineTerminator, incl.
/// U+FEFF). Unicode `White_Space` also lists U+0085 (NEL), which JavaScript
/// does not strip.
pub fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{FEFF}')
}

/// `LocalDirEntry`.
fn list_directory(target: &FsTarget, signal: Option<&Signal>) -> Result<Vec<FsDirEntry>, FsError> {
    throw_if_aborted(signal, "list")?;
    let info = probe(&target.target_key).map_err(|error| relabel_stat(error, "list", &target.display_path))?;
    let Some(info) = info else {
        return Err(FsError::new(
            format!("cannot list \"{}\": not found", target.display_path),
            FsErrorCode::NotFound,
        ));
    };
    if info.file_type != FileType::Directory {
        return Err(FsError::new(
            format!("cannot list \"{}\": not a directory", target.display_path),
            FsErrorCode::NotDirectory,
        ));
    }
    let mut names: Vec<String> = Vec::new();
    let entries = fs::read_dir(&target.target_key)
        .map_err(|error| IoFailure::new(error, "scandir", &target.target_key).classify("list", &target.display_path))?;
    for entry in entries {
        let entry = entry
            .map_err(|error| IoFailure::new(error, "scandir", &target.target_key).classify("list", &target.display_path))?;
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    throw_if_aborted(signal, "list")?;
    let collator = crate::js_text::collator(&crate::js_text::host_locale()).ok();
    names.sort_by(|left, right| match &collator {
        Some(collator) => collator.compare(left, right),
        None => left.cmp(right),
    });
    let mut result = Vec::new();
    for name in names {
        throw_if_aborted(signal, "list")?;
        let child_display = local_display_path(&target.display_path, &name);
        let child = resolve_local_target(&target.target_key, &name)
            .and_then(|identity| {
                let info = probe(&identity.target_key)?;
                Ok((identity, info))
            })
            .map_err(|error| relabel_stat(error, "list", &child_display))?;
        let (identity, info) = child;
        result.push(FsDirEntry {
            name,
            file_type: info.as_ref().map_or(FileType::Other, |i| i.file_type),
            target: FsTarget {
                target_key: identity.target_key,
                display_path: child_display,
            },
            version: info.as_ref().map(|i| i.version.clone()),
            size: info
                .as_ref()
                .filter(|i| i.file_type == FileType::File)
                .map(|i| i.size),
        });
        throw_if_aborted(signal, "list")?;
    }
    Ok(result)
}

/// `fsErrorFromErrno(op, display, error)` applied to an already-typed failure
/// returns it unchanged, like the original.
fn relabel_stat(error: FsError, _operation: &str, _display: &str) -> FsError {
    error
}

fn not_text(verb: &str, display: &str) -> FsError {
    FsError::new(
        format!("cannot {verb} \"{display}\": invalid UTF-8 text"),
        FsErrorCode::NotText,
    )
}

/// `new TextDecoder('utf-8', { fatal: true }).decode(bytes)`: strict, strips one leading BOM.
pub fn decode_utf8(bytes: &[u8], verb: &str, display: &str) -> Result<String, FsError> {
    let text = std::str::from_utf8(bytes).map_err(|_| not_text(verb, display))?;
    Ok(text.strip_prefix('\u{FEFF}').unwrap_or(text).to_owned())
}

fn stat_regular_file(target: &FsTarget, signal: Option<&Signal>) -> Result<fs::Metadata, FsError> {
    throw_if_aborted(signal, "read")?;
    let meta = fs::metadata(&target.target_key)
        .map_err(|error| IoFailure::new(error, "stat", &target.target_key).classify("read", &target.display_path))?;
    if !meta.is_file() {
        return Err(FsError::new(
            format!("cannot read \"{}\": not a regular file", target.display_path),
            FsErrorCode::NotRegularFile,
        ));
    }
    Ok(meta)
}

fn read_file(path: &str, display: &str, verb: &str, signal: Option<&Signal>) -> Result<Vec<u8>, FsError> {
    let mut file = fs::File::open(path).map_err(|error| IoFailure::new(error, "open", path).classify(verb, display))?;
    let mut out = Vec::new();
    let mut buffer = vec![0u8; STREAM_CHUNK_BYTES];
    loop {
        if aborted(signal) {
            return Err(FsError::new(format!("{verb} aborted"), FsErrorCode::Aborted));
        }
        let read = file
            .read(&mut buffer)
            .map_err(|error| IoFailure::new(error, "read", path).classify(verb, display))?;
        if read == 0 {
            return Ok(out);
        }
        out.extend_from_slice(&buffer[..read]);
    }
}

/// `readWholeText(target, signal)`.
pub fn read_whole_text(target: &FsTarget, signal: Option<&Signal>) -> Result<String, FsError> {
    stat_regular_file(target, signal)?;
    let raw = read_file(&target.target_key, &target.display_path, "read", signal)?;
    throw_if_aborted(signal, "read")?;
    if raw[..raw.len().min(BINARY_SAMPLE_BYTES)].contains(&0) {
        return Err(FsError::new(
            format!("cannot read \"{}\": binary file", target.display_path),
            FsErrorCode::NotText,
        ));
    }
    decode_utf8(&raw, "read", &target.display_path)
}

/// `readWholeBytes(target, signal, maxBytes)`.
pub fn read_whole_bytes(target: &FsTarget, signal: Option<&Signal>, max_bytes: u64) -> Result<Vec<u8>, FsError> {
    let meta = stat_regular_file(target, signal)?;
    if meta.len() > max_bytes {
        return Err(FsError::new(
            format!(
                "cannot read \"{}\": {} bytes exceeds the {max_bytes}-byte limit",
                target.display_path,
                meta.len()
            ),
            FsErrorCode::TooLarge,
        ));
    }
    let file = fs::File::open(&target.target_key)
        .map_err(|error| IoFailure::new(error, "open", &target.target_key).classify("read", &target.display_path))?;
    // createReadStream({ end: maxBytes }) reads at most maxBytes + 1 bytes.
    let mut limited = file.take(max_bytes + 1);
    let mut out = Vec::new();
    let mut buffer = vec![0u8; STREAM_CHUNK_BYTES];
    loop {
        if aborted(signal) {
            return Err(FsError::new("read aborted", FsErrorCode::Aborted));
        }
        let read = limited
            .read(&mut buffer)
            .map_err(|error| IoFailure::new(error, "read", &target.target_key).classify("read", &target.display_path))?;
        if read == 0 {
            return Ok(out);
        }
        if (out.len() + read) as u64 > max_bytes {
            return Err(FsError::new(
                format!(
                    "cannot read \"{}\": content exceeds the {max_bytes}-byte limit",
                    target.display_path
                ),
                FsErrorCode::TooLarge,
            ));
        }
        out.extend_from_slice(&buffer[..read]);
    }
}

/// `readByteWindow(target, { offset, length }, signal)`.
pub fn read_byte_window(target: &FsTarget, offset: u64, length: u64, signal: Option<&Signal>) -> Result<Vec<u8>, FsError> {
    stat_regular_file(target, signal)?;
    if length == 0 {
        return Ok(Vec::new());
    }
    let mut file = fs::File::open(&target.target_key)
        .map_err(|error| IoFailure::new(error, "open", &target.target_key).classify("read", &target.display_path))?;
    file.seek(SeekFrom::Start(offset))
        .map_err(|error| IoFailure::new(error, "read", &target.target_key).classify("read", &target.display_path))?;
    let mut out = Vec::new();
    let mut limited = file.take(length);
    let mut buffer = vec![0u8; STREAM_CHUNK_BYTES];
    loop {
        if aborted(signal) {
            return Err(FsError::new("read aborted", FsErrorCode::Aborted));
        }
        let read = limited
            .read(&mut buffer)
            .map_err(|error| IoFailure::new(error, "read", &target.target_key).classify("read", &target.display_path))?;
        if read == 0 {
            return Ok(out);
        }
        out.extend_from_slice(&buffer[..read]);
    }
}

/// `streamWholeText(target, signal)`: decoded chunks, binary sample over the first 8 KiB.
struct TextStream {
    file: Option<fs::File>,
    display: String,
    key: String,
    signal: Option<Signal>,
    pending: Vec<u8>,
    sampled: usize,
    started: bool,
    finished: bool,
}

impl Iterator for TextStream {
    type Item = Result<String, FsError>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        let result = self.step();
        if !matches!(result, Some(Ok(_))) {
            self.finished = true;
        }
        result
    }
}

impl TextStream {
    fn fail(&self, error: FsError) -> Option<Result<String, FsError>> {
        Some(Err(error))
    }
    fn step(&mut self) -> Option<Result<String, FsError>> {
        if aborted(self.signal.as_ref()) {
            return self.fail(FsError::new("read aborted", FsErrorCode::Aborted));
        }
        let Some(file) = self.file.as_mut() else {
            return None;
        };
        let mut buffer = vec![0u8; STREAM_CHUNK_BYTES];
        let read = match file.read(&mut buffer) {
            Ok(read) => read,
            Err(error) => return self.fail(IoFailure::new(error, "read", &self.key).classify("read", &self.display)),
        };
        if read == 0 {
            // decoder.decode() flush.
            self.file = None;
            if !self.pending.is_empty() {
                return self.fail(not_text("read", &self.display));
            }
            return Some(Ok(String::new()));
        }
        let chunk = &buffer[..read];
        if self.sampled < BINARY_SAMPLE_BYTES {
            let take = chunk.len().min(BINARY_SAMPLE_BYTES - self.sampled);
            if chunk[..take].contains(&0) {
                return self.fail(FsError::new(
                    format!("cannot read \"{}\": binary file", self.display),
                    FsErrorCode::NotText,
                ));
            }
            self.sampled += take;
        }
        self.pending.extend_from_slice(chunk);
        let valid = match std::str::from_utf8(&self.pending) {
            Ok(_) => self.pending.len(),
            Err(error) if error.error_len().is_none() => error.valid_up_to(),
            Err(_) => return self.fail(not_text("read", &self.display)),
        };
        let rest = self.pending.split_off(valid);
        let bytes = std::mem::replace(&mut self.pending, rest);
        let mut text = String::from_utf8(bytes).expect("validated");
        if !self.started && !text.is_empty() {
            self.started = true;
            if text.starts_with('\u{FEFF}') {
                text.drain(..3);
            }
        }
        Some(Ok(text))
    }
}

pub fn stream_whole_text(target: &FsTarget, signal: Option<&Signal>) -> Result<TextChunks, FsError> {
    stat_regular_file(target, signal)?;
    let file = fs::File::open(&target.target_key)
        .map_err(|error| IoFailure::new(error, "open", &target.target_key).classify("read", &target.display_path))?;
    Ok(Box::new(TextStream {
        file: Some(file),
        display: target.display_path.clone(),
        key: target.target_key.clone(),
        signal: signal.cloned(),
        pending: Vec::new(),
        sampled: 0,
        started: false,
        finished: false,
    }))
}

// --- Writing ---

enum WriteFailure {
    Typed(FsError),
    Io(IoFailure),
}

impl From<FsError> for WriteFailure {
    fn from(error: FsError) -> Self {
        WriteFailure::Typed(error)
    }
}

/// `writeIoError(path, error)`.
fn write_io_error(display: &str, failure: WriteFailure) -> FsError {
    match failure {
        WriteFailure::Typed(error) => error,
        WriteFailure::Io(failure) if failure.is_permission() => FsError::new(
            format!("cannot write \"{display}\": permission denied"),
            FsErrorCode::PermissionDenied,
        ),
        WriteFailure::Io(failure) => FsError::new(
            format!("cannot write \"{display}\": {}", failure.message()),
            FsErrorCode::IoError,
        ),
    }
}

fn failure_message(failure: &WriteFailure) -> String {
    match failure {
        WriteFailure::Typed(error) => error.message.clone(),
        WriteFailure::Io(failure) => failure.message(),
    }
}

/// Options of `writeFileAtomic`.
#[derive(Default)]
pub struct WriteOptions<'a> {
    pub display_path: Option<&'a str>,
    pub create_if_absent: bool,
    pub existing_destination: Option<bool>,
}

fn io<T>(result: io::Result<T>, syscall: &'static str, path: &str) -> Result<T, WriteFailure> {
    result.map_err(|error| WriteFailure::Io(IoFailure::new(error, syscall, path)))
}

/// `throwGuardedCreateFailure(error, path, display)`.
fn guarded_create_failure(error: IoFailure, path: &str, display: &str) -> WriteFailure {
    let existing = match fs::symlink_metadata(path) {
        Ok(meta) => Some(meta),
        Err(metadata_error) => {
            let failure = IoFailure::new(metadata_error, "lstat", path);
            if !failure.is_missing() {
                return WriteFailure::Typed(FsError::new(
                    format!("cannot write \"{display}\": {}", failure.message()),
                    FsErrorCode::IoError,
                ));
            }
            None
        }
    };
    if let Some(meta) = existing {
        if !meta.is_file() {
            return WriteFailure::Typed(FsError::new(
                format!("cannot write \"{display}\": not a regular file"),
                FsErrorCode::NotRegularFile,
            ));
        }
        return WriteFailure::Typed(FsError::new(
            format!("cannot overwrite existing \"{display}\" without reading it first"),
            FsErrorCode::NotObserved,
        ));
    }
    if error.code() == "EEXIST" {
        return WriteFailure::Typed(FsError::new(
            format!("cannot overwrite existing \"{display}\" without reading it first"),
            FsErrorCode::NotObserved,
        ));
    }
    WriteFailure::Typed(FsError::new(
        format!("cannot write \"{display}\": {}", error.message()),
        FsErrorCode::IoError,
    ))
}

fn create_private_dir(path: &str) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(path)?;
    set_mode(path, 0o700)
}

fn set_mode(path: &str, mode: u32) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(mode))
    }
    #[cfg(windows)]
    {
        // libuv chmod: only the owner-write bit maps to FILE_ATTRIBUTE_READONLY.
        let mut permissions = fs::metadata(path)?.permissions();
        permissions.set_readonly(mode & 0o200 == 0);
        fs::set_permissions(path, permissions)
    }
}

/// `handle.chmod(mode)`: through the open handle (libuv `fchmod`; on Windows
/// only the owner-write bit maps to `FILE_ATTRIBUTE_READONLY`).
fn set_handle_mode(file: &fs::File, mode: u32) -> io::Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(fs::Permissions::from_mode(mode))
    }
    #[cfg(windows)]
    {
        let mut permissions = file.metadata()?.permissions();
        permissions.set_readonly(mode & 0o200 == 0);
        file.set_permissions(permissions)
    }
}

fn open_exclusive(path: &str) -> io::Result<fs::File> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    options.open(path)
}

/// `writeFileAtomic(path, content, mode, signal, internals, options)`.
pub fn write_file_atomic(
    path: &str,
    content: &[u8],
    mode: Option<u32>,
    signal: Option<&Signal>,
    options: WriteOptions<'_>,
) -> Result<(), FsError> {
    let display = options.display_path.unwrap_or(path).to_owned();
    let existing_destination = options.existing_destination.unwrap_or(mode.is_some());
    throw_if_aborted(signal, "write")?;
    let directory = paths::dirname(path);
    fs::create_dir_all(&directory)
        .map_err(|error| write_io_error(&display, WriteFailure::Io(IoFailure::new(error, "mkdir", &directory))))?;
    throw_if_aborted(signal, "write")?;
    let base = paths::basename(path);
    let staging_name = format!(".{base}.{}.{}.tmpdir", std::process::id(), uuid::Uuid::new_v4());
    let staging_dir = paths::join(&[&directory, &staging_name]);
    let temp_path = paths::join(&[&staging_dir, &format!("{base}.tmp")]);
    let mut staging_created = false;

    let attempt = (|| -> Result<(), WriteFailure> {
        io(create_private_dir(&staging_dir), "mkdir", &staging_dir)?;
        staging_created = true;
        let handle = io(open_exclusive(&temp_path), "open", &temp_path)?;
        // Every step on the open handle, as `handle.chmod`/`writeFile`/`sync`.
        let staged = (|| -> Result<(), WriteFailure> {
            io(set_handle_mode(&handle, 0o600), "fchmod", &temp_path)?;
            #[cfg(windows)]
            if existing_destination {
                win32::copy_file_dacl(path, &temp_path).map_err(WriteFailure::Io)?;
            }
            #[cfg(not(windows))]
            let _ = existing_destination;
            if aborted(signal) {
                return Err(WriteFailure::Typed(FsError::new("write aborted", FsErrorCode::Aborted)));
            }
            let mut writer = &handle;
            io(writer.write_all(content), "write", &temp_path)?;
            io(handle.sync_all(), "fsync", &temp_path)?;
            if let Some(mode) = mode {
                io(set_handle_mode(&handle, mode), "fchmod", &temp_path)?;
            }
            Ok(())
        })();
        // `await handle.close()` before publication: a failed close is a failed write.
        match staged {
            Ok(()) => io(crate::file_version::close_file(handle), "close", &temp_path)?,
            Err(failure) => {
                if let Err(close_error) = crate::file_version::close_file(handle) {
                    let failure = write_io_error(&display, failure);
                    let close = failure_message(&WriteFailure::Io(IoFailure::new(close_error, "close", &temp_path)));
                    return Err(WriteFailure::Typed(FsError::new(
                        format!("write failed ({}) and temp close failed ({close})", failure.message),
                        FsErrorCode::NotFound,
                    )));
                }
                return Err(failure);
            }
        }
        throw_if_aborted(signal, "write")?;
        if options.create_if_absent {
            if let Err(error) = fs::hard_link(&temp_path, path) {
                let mut failure = IoFailure::new(error, "link", &temp_path);
                failure.dest = Some(path.to_owned());
                return Err(guarded_create_failure(failure, path, &display));
            }
        } else if paths::WINDOWS && existing_destination {
            #[cfg(windows)]
            if let Err(failure) = win32::replace_file(path, &temp_path) {
                if failure.code() != "ENOENT" {
                    return Err(WriteFailure::Io(failure));
                }
                rename(&temp_path, path)?;
            }
        } else {
            rename(&temp_path, path)?;
        }
        let _ = fs::remove_dir_all(&staging_dir);
        Ok(())
    })();
    let Err(failure) = attempt else {
        return Ok(());
    };
    let failure = write_io_error(&display, failure);
    if !staging_created {
        return Err(failure);
    }
    match fs::remove_dir_all(&staging_dir) {
        Ok(()) => Err(failure),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Err(failure),
        Err(error) => Err(FsError::new(
            format!(
                "write failed ({}) and temp cleanup failed ({})",
                failure.message,
                failure_message(&WriteFailure::Io(IoFailure::new(error, "rm", &staging_dir)))
            ),
            FsErrorCode::NotFound,
        )),
    }
}

fn rename(from: &str, to: &str) -> Result<(), WriteFailure> {
    fs::rename(from, to).map_err(|error| {
        let mut failure = IoFailure::new(error, "rename", from);
        failure.dest = Some(to.to_owned());
        WriteFailure::Io(failure)
    })
}

/// `removeFile(absolutePath, displayPath)`: Node's non-recursive `rm`.
pub fn remove_file(path: &str, display: &str) -> Result<(), FsError> {
    let failure = |message: String, permission: bool| {
        FsError::new(
            format!("cannot delete \"{display}\": {message}"),
            if permission {
                FsErrorCode::PermissionDenied
            } else {
                FsErrorCode::IoError
            },
        )
    };
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => {
            return Err(failure(
                format!("Path is a directory: rm returned EISDIR (is a directory) {path}"),
                false,
            ))
        }
        Ok(_) => {}
        Err(error) => {
            let io = IoFailure::new(error, "lstat", path);
            return Err(failure(io.message(), io.is_permission()));
        }
    }
    fs::remove_file(path).map_err(|error| {
        let io = IoFailure::new(error, "unlink", path);
        failure(io.message(), io.is_permission())
    })
}

// --- Editing ---

/// Line ending style detected before LF normalization.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineEndings {
    Lf,
    Crlf,
}

/// `normalizeLineEndings(content)`.
pub fn normalize_line_endings(content: &str) -> String {
    content.replace("\r\n", "\n")
}

/// The first `limit` UTF-16 code units of `text` (a split surrogate pair is dropped).
fn utf16_prefix(text: &str, limit: usize) -> &str {
    let mut units = 0;
    for (index, ch) in text.char_indices() {
        units += ch.len_utf16();
        if units > limit {
            return &text[..index];
        }
    }
    text
}

fn detect_line_endings(raw: &str) -> LineEndings {
    let sample = utf16_prefix(raw, 4096);
    let crlf = sample.matches("\r\n").count();
    let lf = sample.matches('\n').count() - crlf;
    if crlf > lf {
        LineEndings::Crlf
    } else {
        LineEndings::Lf
    }
}

/// `restoreLineEndings(content, lineEndings)`.
pub fn restore_line_endings(content: &str, endings: LineEndings) -> String {
    match endings {
        LineEndings::Lf => content.to_owned(),
        LineEndings::Crlf => normalize_line_endings(content).replace('\n', "\r\n"),
    }
}

/// `readForEdit(absolutePath, displayPath, signal)`.
pub fn read_for_edit(path: &str, display: &str, signal: Option<&Signal>) -> Result<(String, LineEndings), FsError> {
    throw_if_aborted(signal, "edit")?;
    let buffer = read_file(path, display, "edit", signal)?;
    throw_if_aborted(signal, "edit")?;
    if buffer.contains(&0) {
        return Err(FsError::new(
            format!("cannot edit \"{display}\": binary file"),
            FsErrorCode::NotText,
        ));
    }
    let raw = decode_utf8(&buffer, "edit", display)?;
    Ok((normalize_line_endings(&raw), detect_line_endings(&raw)))
}

/// `readTextForDiff(absolutePath, maxBytes, signal)`.
pub fn read_text_for_diff(path: &str, max_bytes: f64, signal: Option<&Signal>) -> Result<Option<String>, FsError> {
    throw_if_aborted(signal, "read")?;
    let Ok(mut handle) = fs::File::open(path) else {
        return Ok(None);
    };
    throw_if_aborted(signal, "read")?;
    let Ok(meta) = handle.metadata() else {
        return Ok(None);
    };
    throw_if_aborted(signal, "read")?;
    if !meta.is_file() || meta.len() as f64 >= max_bytes {
        return Ok(None);
    }
    let opened = meta.len() as usize;
    let mut buffer = vec![0u8; opened + 1];
    let mut total = 0;
    while total < buffer.len() {
        throw_if_aborted(signal, "read")?;
        let length = (buffer.len() - total).min(DIFF_BASIS_READ_CHUNK_BYTES);
        match handle.read(&mut buffer[total..total + length]) {
            Ok(0) => break,
            Ok(read) => total += read,
            Err(_) => return Ok(None),
        }
    }
    drop(handle);
    throw_if_aborted(signal, "read")?;
    if total != opened {
        return Ok(None);
    }
    let basis = &buffer[..total];
    if basis.contains(&0) {
        return Ok(None);
    }
    Ok(decode_utf8(basis, "read", path).ok().map(|text| normalize_line_endings(&text)))
}

/// `applyLiteralEdit(content, oldString, newString, replaceAll, displayPath)`.
pub fn apply_literal_edit(
    content: &str,
    old_string: &str,
    new_string: &str,
    replace_all: bool,
    display: &str,
) -> Result<(String, usize), FsError> {
    let old = normalize_line_endings(old_string);
    if old.is_empty() {
        return Err(FsError::new(
            "old_string must be a non-empty string",
            FsErrorCode::EditNotFound,
        ));
    }
    let new = normalize_line_endings(new_string);
    let replacements = content.matches(old.as_str()).count();
    if replacements == 0 {
        return Err(FsError::new(
            format!("old_string was not found in \"{display}\""),
            FsErrorCode::EditNotFound,
        ));
    }
    if !replace_all && replacements > 1 {
        return Err(FsError::new(
            format!("old_string matched {replacements} times in \"{display}\"; provide a more specific old_string or set replace_all to true"),
            FsErrorCode::AmbiguousEdit,
        ));
    }
    Ok((content.replace(old.as_str(), &new), replacements))
}

/// `applyHunks(before, hunks)` over Rust strings: the applied text, or the
/// failing hunk's patch line and stage.
pub fn apply_hunks_str(before: &str, hunks: &[PatchHunk]) -> Result<String, (u64, &'static str)> {
    use crate::wire_records::port_types_8472331fd03d::N_18_T_HunkApplyFailure_f_stage as Stage;
    let units: Vec<u16> = before.encode_utf16().collect();
    match fs_patch::apply_hunks(&units, hunks) {
        fs_patch::ApplyHunksResult::V0(ok) => Ok(String::from_utf16_lossy(&ok.f_after.0)),
        fs_patch::ApplyHunksResult::V1(failed) => Err((
            failed.f_failure.f_hunkLineNumber.get() as u64,
            match failed.f_failure.f_stage {
                Stage::V0 => "context",
                Stage::V1 => "oldLines",
            },
        )),
    }
}

// --- The provider ---

/// `Config` of dsh-fs-local, after schemastery applied the defaults.
#[derive(Clone, Debug)]
pub struct LocalConfig {
    pub cwd: String,
    pub diff_basis_max_bytes: f64,
}

impl LocalConfig {
    /// `LocalFileSystem.Config(config)` then the constructor check.
    pub fn parse(config: &serde_json::Value) -> Result<Self, String> {
        let config = &super::search::config_object(config)?;
        let cwd = match config.get("cwd") {
            None | Some(serde_json::Value::Null) => paths::process_cwd(),
            Some(serde_json::Value::String(cwd)) => cwd.clone(),
            Some(other) => return Err(format!("$.cwd expected string but got {}", super::search::js_string(other))),
        };
        let diff = super::search::config_number(config, "diffBasisMaxBytes", DEFAULT_DIFF_BASIS_MAX_BYTES)?;
        let safe = diff.is_finite() && diff.fract() == 0.0 && diff.abs() <= 9_007_199_254_740_991.0;
        if !safe || diff <= 0.0 || diff > MAX_DIFF_BASIS_BYTES {
            return Err(format!(
                "fs-local: diffBasisMaxBytes must be a positive safe integer no greater than {}",
                MAX_DIFF_BASIS_BYTES as u64
            ));
        }
        Ok(Self {
            cwd,
            diff_basis_max_bytes: diff,
        })
    }
}

/// The host-filesystem backend (`LocalFileSystem`).
pub struct LocalFileSystem {
    pub config: LocalConfig,
    locks: Mutex<HashMap<String, Arc<Mutex<()>>>>,
}

impl LocalFileSystem {
    pub fn new(config: LocalConfig) -> Self {
        Self {
            config,
            locks: Mutex::new(HashMap::new()),
        }
    }

    /// `withLocks(keys, op)`: distinct keys acquired in lexical (UTF-16) order.
    fn with_locks<T>(&self, keys: &[&str], op: impl FnOnce() -> T) -> T {
        let mut ordered: Vec<&str> = keys.to_vec();
        ordered.sort_by(|a, b| a.encode_utf16().cmp(b.encode_utf16()));
        ordered.dedup();
        let mutexes: Vec<Arc<Mutex<()>>> = {
            let mut locks = self.locks.lock().unwrap_or_else(|e| e.into_inner());
            ordered
                .iter()
                .map(|key| locks.entry((*key).to_owned()).or_default().clone())
                .collect()
        };
        let guards: Vec<_> = mutexes
            .iter()
            .map(|mutex| mutex.lock().unwrap_or_else(|e| e.into_inner()))
            .collect();
        let result = op();
        drop(guards);
        let mut locks = self.locks.lock().unwrap_or_else(|e| e.into_inner());
        for (key, mutex) in ordered.iter().zip(mutexes) {
            if Arc::strong_count(&mutex) == 2 {
                locks.remove(*key);
            }
        }
        result
    }

    fn write_target(&self, target: &FsTarget, expected: Option<&FsWriteIntent>) -> Result<Option<PathInfo>, FsError> {
        let existing = probe(&target.target_key)?;
        if existing.as_ref().is_some_and(|e| e.file_type != FileType::File) {
            return Err(FsError::new(
                format!("cannot write \"{}\": not a regular file", target.display_path),
                FsErrorCode::NotRegularFile,
            ));
        }
        match expected {
            Some(FsWriteIntent::ReplaceIfVersion(version)) => match &existing {
                None => {
                    return Err(FsError::new(
                        format!("cannot write \"{}\": file no longer exists", target.display_path),
                        FsErrorCode::StaleVersion,
                    ))
                }
                Some(info) if &info.version != version => {
                    return Err(FsError::new(
                        format!("cannot write \"{}\": file changed since it was read", target.display_path),
                        FsErrorCode::StaleVersion,
                    ))
                }
                Some(_) => {}
            },
            Some(FsWriteIntent::CreateIfAbsent) if existing.is_some() => {
                return Err(FsError::new(
                    format!("cannot overwrite existing \"{}\" without reading it first", target.display_path),
                    FsErrorCode::NotObserved,
                ))
            }
            _ => {}
        }
        Ok(existing)
    }

    fn require_file(&self, target: &FsTarget, expected: Option<&FsVersion>, verb: &str) -> Result<PathInfo, FsError> {
        let stale = || {
            FsError::new(
                format!("cannot {verb} \"{}\": file changed since it was read", target.display_path),
                FsErrorCode::StaleVersion,
            )
        };
        let Some(existing) = probe(&target.target_key)? else {
            return Err(stale());
        };
        if existing.file_type != FileType::File {
            return Err(FsError::new(
                format!("cannot {verb} \"{}\": not a regular file", target.display_path),
                FsErrorCode::NotRegularFile,
            ));
        }
        if expected.is_some_and(|version| &existing.version != version) {
            return Err(stale());
        }
        Ok(existing)
    }

    fn patch_content(&self, target: &FsTarget, before: &str, hunks: &[PatchHunk]) -> Result<String, FsError> {
        match apply_hunks_str(before, hunks) {
            Ok(after) => Ok(after),
            Err((line, stage)) => Err(FsError::new(
                format!(
                    "cannot patch \"{}\": hunk at patch line {line} ({stage}) does not match",
                    target.display_path
                ),
                FsErrorCode::PatchMismatch,
            )),
        }
    }

    fn version_after_write(&self, after: Option<PathInfo>, target: &FsTarget) -> FsVersion {
        after.map_or_else(|| format!("missing:{}", target.target_key), |info| info.version)
    }

    fn diffable(&self, content: &str) -> bool {
        (content.len() as f64) < self.config.diff_basis_max_bytes
    }
}

impl FileSystem for LocalFileSystem {
    fn watch(&self, target: &FsTarget, changed: WatchCallback, signal: Option<&Signal>) -> Result<WatchClose, FsError> {
        if aborted(signal) {
            return Err(FsError::new("This operation was aborted", FsErrorCode::Aborted));
        }
        let path = paths::resolve(&[&self.process_path(target)]);
        let directory = self.stat(target, signal)?.is_some_and(|info| info.file_type == FileType::Directory);
        if aborted(signal) {
            return Err(FsError::new("This operation was aborted", FsErrorCode::Aborted));
        }
        #[cfg(windows)]
        {
            let watch = crate::local_watch::LocalWatch::open(
                Path::new(&path),
                directory,
                move |result| changed(result.err()),
                || signal.is_some_and(|s| *s.borrow()),
            )
            .map_err(|message| FsError::new(message, FsErrorCode::IoError))?;
            Ok(Box::new(move || watch.close()))
        }
        #[cfg(unix)]
        {
            let close = super::watch::open(&path, directory, changed)?;
            if aborted(signal) {
                close().map_err(|message| FsError::new(message, FsErrorCode::IoError))?;
                return Err(FsError::new("This operation was aborted", FsErrorCode::Aborted));
            }
            Ok(close)
        }
    }

    fn resolve(&self, path: &str, cwd: Option<&str>, signal: Option<&Signal>) -> Result<FsTarget, FsError> {
        if aborted(signal) {
            return Err(FsError::new("resolve aborted", FsErrorCode::Aborted));
        }
        let local = resolve_local_target(cwd.unwrap_or(&self.config.cwd), &expand_home_prefix(path))?;
        if aborted(signal) {
            return Err(FsError::new("resolve aborted", FsErrorCode::Aborted));
        }
        Ok(local)
    }

    fn process_path(&self, target: &FsTarget) -> String {
        target.target_key.clone()
    }

    fn process_path_from_host_path(&self, host_path: &str) -> Option<String> {
        paths::is_absolute(host_path).then(|| paths::resolve(&[host_path]))
    }

    fn file_url(&self, target: &FsTarget) -> String {
        paths::path_to_file_url(&self.process_path(target))
    }

    fn contains(&self, parent: &FsTarget, child: &FsTarget) -> bool {
        let path = paths::relative(&self.process_path(parent), &self.process_path(child));
        path.is_empty()
            || (path != ".." && !path.starts_with(&format!("..{}", paths::sep())) && !paths::is_absolute(&path))
    }

    fn stat(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<Option<FsInfo>, FsError> {
        if aborted(signal) {
            return Err(FsError::new("stat aborted", FsErrorCode::Aborted));
        }
        let info = probe(&target.target_key)?;
        if aborted(signal) {
            return Err(FsError::new("stat aborted", FsErrorCode::Aborted));
        }
        Ok(info.map(|info| FsInfo {
            version: info.version,
            file_type: info.file_type,
            size: Some(info.size),
        }))
    }

    fn lstat(&self, path: &str, cwd: Option<&str>, signal: Option<&Signal>) -> Result<Option<FsPathInfo>, FsError> {
        if aborted(signal) {
            return Err(FsError::new("lstat aborted", FsErrorCode::Aborted));
        }
        if js_trim(path).is_empty() {
            return Err(FsError::new(
                "file_path must be a non-empty string",
                FsErrorCode::NotFound,
            ));
        }
        let cwd = cwd.unwrap_or(&self.config.cwd);
        let info = probe_no_follow(&local_display_path(cwd, &expand_home_prefix(path)))?;
        if aborted(signal) {
            return Err(FsError::new("lstat aborted", FsErrorCode::Aborted));
        }
        Ok(info.map(|info| FsPathInfo {
            version: info.version,
            path_type: info.path_type,
            size: Some(info.size),
        }))
    }

    fn read_text(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<String, FsError> {
        read_whole_text(target, signal)
    }

    fn stream_text(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<TextChunks, FsError> {
        stream_whole_text(target, signal)
    }

    fn read_bytes(&self, target: &FsTarget, signal: Option<&Signal>, max_bytes: u64) -> Result<Vec<u8>, FsError> {
        read_whole_bytes(target, signal, max_bytes)
    }

    fn read_byte_range(&self, target: &FsTarget, offset: u64, length: u64, signal: Option<&Signal>) -> Result<Vec<u8>, FsError> {
        read_byte_window(target, offset, length, signal)
    }

    fn list_dir(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<Vec<FsDirEntry>, FsError> {
        list_directory(target, signal)
    }

    fn write_text(
        &self,
        target: &FsTarget,
        content: &str,
        expected: Option<&FsWriteIntent>,
        signal: Option<&Signal>,
        _sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsWriteOutcome, FsError> {
        self.with_locks(&[&target.target_key], || {
            let existing = self.write_target(target, expected)?;
            let before = if existing.is_some() && self.diffable(content) {
                read_text_for_diff(&target.target_key, self.config.diff_basis_max_bytes, signal)?
            } else {
                None
            };
            write_file_atomic(
                &target.target_key,
                content.as_bytes(),
                existing.as_ref().map(|e| e.mode),
                signal,
                WriteOptions {
                    display_path: Some(&target.display_path),
                    create_if_absent: matches!(expected, Some(FsWriteIntent::CreateIfAbsent)),
                    existing_destination: None,
                },
            )?;
            let after = probe(&target.target_key)?;
            Ok(FsWriteOutcome {
                operation: if existing.is_some() {
                    WriteOperation::Update
                } else {
                    WriteOperation::Create
                },
                version: self.version_after_write(after, target),
                before,
                after: normalize_line_endings(content),
            })
        })
    }

    fn write_bytes(
        &self,
        target: &FsTarget,
        data: &[u8],
        expected: Option<&FsWriteIntent>,
        signal: Option<&Signal>,
        _sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsWriteBytesOutcome, FsError> {
        self.with_locks(&[&target.target_key], || {
            let existing = self.write_target(target, expected)?;
            write_file_atomic(
                &target.target_key,
                data,
                existing.as_ref().map(|e| e.mode),
                signal,
                WriteOptions {
                    display_path: Some(&target.display_path),
                    create_if_absent: matches!(expected, Some(FsWriteIntent::CreateIfAbsent)),
                    existing_destination: None,
                },
            )?;
            let after = probe(&target.target_key)?;
            Ok(FsWriteBytesOutcome {
                operation: if existing.is_some() {
                    WriteOperation::Update
                } else {
                    WriteOperation::Create
                },
                version: self.version_after_write(after, target),
            })
        })
    }

    fn edit_text(
        &self,
        target: &FsTarget,
        edit: &FsEditRequest,
        expected: Option<&FsVersion>,
        signal: Option<&Signal>,
        _sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsEditOutcome, FsError> {
        self.with_locks(&[&target.target_key], || {
            let stale = || {
                FsError::new(
                    format!("cannot edit \"{}\": file changed since it was read", target.display_path),
                    FsErrorCode::StaleVersion,
                )
            };
            let Some(existing) = probe(&target.target_key)? else {
                return Err(stale());
            };
            if existing.file_type != FileType::File {
                return Err(FsError::new(
                    format!("cannot edit \"{}\": not a regular file", target.display_path),
                    FsErrorCode::NotRegularFile,
                ));
            }
            if expected.is_some_and(|version| &existing.version != version) {
                return Err(stale());
            }
            let (original, endings) = read_for_edit(&target.target_key, &target.display_path, signal)?;
            let (edited, _) = apply_literal_edit(
                &original,
                &edit.old_string,
                &edit.new_string,
                edit.replace_all,
                &target.display_path,
            )?;
            let content = restore_line_endings(&edited, endings);
            write_file_atomic(
                &target.target_key,
                content.as_bytes(),
                Some(existing.mode),
                signal,
                WriteOptions {
                    display_path: Some(&target.display_path),
                    ..Default::default()
                },
            )?;
            let after = probe(&target.target_key)?;
            Ok(FsEditOutcome {
                version: self.version_after_write(after, target),
                before: original,
                after: edited,
            })
        })
    }

    fn patch_text(
        &self,
        target: &FsTarget,
        hunks: &[PatchHunk],
        expected: Option<&FsVersion>,
        signal: Option<&Signal>,
        _sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsEditOutcome, FsError> {
        self.with_locks(&[&target.target_key], || {
            let existing = self.require_file(target, expected, "patch")?;
            let (original, endings) = read_for_edit(&target.target_key, &target.display_path, signal)?;
            let after = self.patch_content(target, &original, hunks)?;
            write_file_atomic(
                &target.target_key,
                restore_line_endings(&after, endings).as_bytes(),
                Some(existing.mode),
                signal,
                WriteOptions {
                    display_path: Some(&target.display_path),
                    ..Default::default()
                },
            )?;
            Ok(FsEditOutcome {
                version: self.version_after_write(probe(&target.target_key)?, target),
                before: original,
                after,
            })
        })
    }

    fn delete_file(
        &self,
        target: &FsTarget,
        expected: Option<&FsVersion>,
        signal: Option<&Signal>,
        _sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsDeleteOutcome, FsError> {
        self.with_locks(&[&target.target_key], || {
            self.require_file(target, expected, "delete")?;
            let before = read_text_for_diff(&target.target_key, self.config.diff_basis_max_bytes, signal)?;
            throw_if_aborted(signal, "delete")?;
            remove_file(&target.target_key, &target.display_path)?;
            Ok(FsDeleteOutcome { before })
        })
    }

    fn move_file(
        &self,
        source: &FsTarget,
        destination: &FsTarget,
        options: &FsMoveOptions<'_>,
        signal: Option<&Signal>,
        _sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsMoveOutcome, FsError> {
        if source.target_key == destination.target_key {
            return Err(FsError::new(
                format!("cannot move \"{}\" to itself", source.display_path),
                FsErrorCode::SameTarget,
            ));
        }
        self.with_locks(&[&source.target_key, &destination.target_key], || {
            let source_info = self.require_file(source, options.expected_source.as_ref(), "move")?;
            let existing = self.write_target(destination, options.expected_destination.as_ref())?;
            let (original, endings) = read_for_edit(&source.target_key, &source.display_path, signal)?;
            let after = match options.hunks {
                None => original.clone(),
                Some(hunks) => self.patch_content(source, &original, hunks)?,
            };
            let content = restore_line_endings(&after, endings);
            let before = if existing.is_some() && self.diffable(&content) {
                read_text_for_diff(&destination.target_key, self.config.diff_basis_max_bytes, signal)?
            } else {
                None
            };
            throw_if_aborted(signal, "move")?;
            write_file_atomic(
                &destination.target_key,
                content.as_bytes(),
                Some(source_info.mode),
                None,
                WriteOptions {
                    display_path: Some(&destination.display_path),
                    create_if_absent: matches!(options.expected_destination, Some(FsWriteIntent::CreateIfAbsent)),
                    existing_destination: Some(existing.is_some()),
                },
            )?;
            let outcome = FsWriteOutcome {
                operation: if existing.is_some() {
                    WriteOperation::Update
                } else {
                    WriteOperation::Create
                },
                version: self.version_after_write(probe(&destination.target_key)?, destination),
                before,
                after,
            };
            let source_before = self.diffable(&original).then(|| original.clone());
            match remove_file(&source.target_key, &source.display_path) {
                Ok(()) => Ok(FsMoveOutcome {
                    source_before,
                    destination: outcome,
                    source_failure: None,
                }),
                Err(error) => Ok(FsMoveOutcome {
                    source_before,
                    destination: outcome,
                    source_failure: Some(FsMoveSourceFailure {
                        code: error.code,
                        message: error.message,
                    }),
                }),
            }
        })
    }
}

/// Win32 security-descriptor helpers (`win32.ts`), plus libuv's stat identity.
#[cfg(windows)]
pub(super) mod win32 {
    use super::IoFailure;
    use crate::plugins::fs::service::PresetErrno;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::Security::{
        GetFileSecurityW, SetFileSecurityW, DACL_SECURITY_INFORMATION,
        PROTECTED_DACL_SECURITY_INFORMATION,
    };
    use windows_sys::Win32::Storage::FileSystem::ReplaceFileW;

    fn wide(path: &str) -> Vec<u16> {
        std::ffi::OsStr::new(&super::paths::to_namespaced_path(path))
            .encode_wide()
            .chain(std::iter::once(0))
            .collect()
    }

    /// `win32Error(syscall, code, path)`: ENOENT for 2/3, EACCES for 5, else
    /// EIO, with the original's own message (not a libuv one).
    fn win32_error(syscall: &'static str, code: u32, path: &str) -> IoFailure {
        let (kind, errno) = match code {
            2 | 3 => (io::ErrorKind::NotFound, "ENOENT"),
            5 => (io::ErrorKind::PermissionDenied, "EACCES"),
            _ => (io::ErrorKind::Other, "EIO"),
        };
        let preset = PresetErrno {
            code: errno,
            message: format!("{syscall} {errno} (Win32 {code}): {path}"),
        };
        IoFailure {
            error: preset.into_io(kind),
            syscall,
            path: path.to_owned(),
            dest: None,
        }
    }

    pub(super) fn read_file_dacl(path: &str) -> Result<Vec<u8>, IoFailure> {
        let native = wide(path);
        let mut needed = 0u32;
        unsafe {
            GetFileSecurityW(native.as_ptr(), DACL_SECURITY_INFORMATION, std::ptr::null_mut(), 0, &mut needed);
        }
        if needed == 0 {
            return Err(win32_error("GetFileSecurityW", unsafe { GetLastError() }, path));
        }
        let mut descriptor = vec![0u8; needed as usize];
        let ok = unsafe {
            GetFileSecurityW(
                native.as_ptr(),
                DACL_SECURITY_INFORMATION,
                descriptor.as_mut_ptr().cast(),
                descriptor.len() as u32,
                &mut needed,
            )
        };
        if ok == 0 {
            return Err(win32_error("GetFileSecurityW", unsafe { GetLastError() }, path));
        }
        descriptor.truncate(needed as usize);
        Ok(descriptor)
    }

    /// `copyFileDaclWin32(source, destination)`.
    pub fn copy_file_dacl(source: &str, destination: &str) -> Result<(), IoFailure> {
        let mut descriptor = read_file_dacl(source)?;
        let native = wide(destination);
        let information = DACL_SECURITY_INFORMATION | PROTECTED_DACL_SECURITY_INFORMATION;
        if unsafe { SetFileSecurityW(native.as_ptr(), information, descriptor.as_mut_ptr().cast()) } == 0 {
            return Err(win32_error("SetFileSecurityW", unsafe { GetLastError() }, destination));
        }
        Ok(())
    }

    /// `replaceFileWin32(replaced, replacement)`.
    pub fn replace_file(replaced: &str, replacement: &str) -> Result<(), IoFailure> {
        let target = wide(replaced);
        let source = wide(replacement);
        let ok = unsafe {
            ReplaceFileW(
                target.as_ptr(),
                source.as_ptr(),
                std::ptr::null(),
                0,
                std::ptr::null(),
                std::ptr::null(),
            )
        };
        if ok == 0 {
            return Err(win32_error("ReplaceFileW", unsafe { GetLastError() }, replaced));
        }
        Ok(())
    }

    /// libuv's bigint stat: volume serial, file index, size, and write/change
    /// times in Unix nanoseconds, plus the metadata, all from one open handle.
    /// Any failure to open or query the handle is the stat error.
    pub fn stat_entry(path: &std::path::Path, follow: bool) -> io::Result<super::Stat> {
        use std::os::windows::fs::OpenOptionsExt;
        const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;
        const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
        let mut options = std::fs::OpenOptions::new();
        options.access_mode(0x80); // FILE_READ_ATTRIBUTES
        options.share_mode(7);
        let mut flags = FILE_FLAG_BACKUP_SEMANTICS;
        if !follow {
            flags |= FILE_FLAG_OPEN_REPARSE_POINT;
        }
        options.custom_flags(flags);
        let file = options.open(path)?;
        // Type and mode only: the size is the version query's own.
        let meta = file.metadata()?;
        let version = crate::file_version::FileVersion::from_entry(&file)?;
        Ok(super::Stat {
            meta,
            version: String::from_utf16_lossy(&version.wire_version().0),
            size: version.size,
        })
    }
}

#[cfg(test)]
#[path = "local_tests.rs"]
mod tests;
