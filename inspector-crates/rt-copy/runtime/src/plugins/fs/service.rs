//! `@deepseek-ai/dsh-fs` (packages/fs/fs): the filesystem Service Definition
//! (`ctx.fs`), its vocabulary, the errno classification and the four `fs/*`
//! events the tools dispatch and the observation policy answers.
//!
//! Design note (original 841f76d → Rust):
//! - The abstract `FileSystem` class becomes the [`FileSystem`] trait; the
//!   service value provided under `fs` is an [`FsService`] holding one
//!   implementation. The original methods are async; here they block, and
//!   tool handlers call them on a blocking thread. Cancellation is the
//!   tool call's [`Signal`], checked where the original checks its
//!   `AbortSignal`.
//! - Branded strings (`FsTargetKey`, `FsVersion`) are plain strings; a
//!   consumer still never parses them.
//! - The `fs/*` events are typed [`Event`]s. A waterfall listener receives
//!   `next` as a closure; [`write_intent`], [`edit_intent`],
//!   [`delete_intent`] and [`observed`] dispatch them like
//!   `ctx.waterfall` / `ctx.emit`.
use crate::fs_patch::PatchHunk;
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::{Context, Event, ServiceBridge};
use std::sync::Arc;

/// Opaque file-version token (`FsVersion`).
pub type FsVersion = String;

/// A path resolved by a backend into a stable identity (`FsTarget`).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FsTarget {
    /// Opaque key for stale guards and target lookup (`targetKey`).
    pub target_key: String,
    /// Path for model/UI-facing output (`displayPath`).
    pub display_path: String,
}

/// `FsInfo.type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileType {
    File,
    Directory,
    Other,
}

impl FileType {
    pub fn as_str(self) -> &'static str {
        match self {
            FileType::File => "file",
            FileType::Directory => "directory",
            FileType::Other => "other",
        }
    }
}

/// `FsPathInfo.type`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathType {
    File,
    Directory,
    Symlink,
    Other,
}

/// Target metadata (`FsInfo`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsInfo {
    pub version: FsVersion,
    pub file_type: FileType,
    pub size: Option<u64>,
}

/// Path metadata without following the final component (`FsPathInfo`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsPathInfo {
    pub version: FsVersion,
    pub path_type: PathType,
    pub size: Option<u64>,
}

/// One direct child returned by `listDir` (`FsDirEntry`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsDirEntry {
    pub name: String,
    pub file_type: FileType,
    pub target: FsTarget,
    pub version: Option<FsVersion>,
    pub size: Option<u64>,
}

/// Guarded write intent (`FsWriteIntent`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FsWriteIntent {
    CreateIfAbsent,
    ReplaceIfVersion(FsVersion),
}

/// One authoritative observation (`FsObservation`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FsObservation {
    Present(FsVersion),
    Absent,
}

/// `FsWriteOutcome.operation`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WriteOperation {
    Create,
    Update,
}

impl WriteOperation {
    pub fn as_str(self) -> &'static str {
        match self {
            WriteOperation::Create => "create",
            WriteOperation::Update => "update",
        }
    }
}

/// Outcome of a full-file write (`FsWriteOutcome`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsWriteOutcome {
    pub operation: WriteOperation,
    pub version: FsVersion,
    /// LF-normalized content before the write, or `None` (`null`).
    pub before: Option<String>,
    pub after: String,
}

/// Outcome of a full-file byte write (`FsWriteBytesOutcome`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsWriteBytesOutcome {
    pub operation: WriteOperation,
    pub version: FsVersion,
}

/// A literal-replacement edit request (`FsEditRequest`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsEditRequest {
    pub old_string: String,
    pub new_string: String,
    pub replace_all: bool,
}

/// Outcome of a literal edit or patch (`FsEditOutcome`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsEditOutcome {
    pub version: FsVersion,
    pub before: String,
    pub after: String,
}

/// Outcome of a guarded delete (`FsDeleteOutcome`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsDeleteOutcome {
    pub before: Option<String>,
}

/// A retained move source (`FsMoveSourceFailure`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsMoveSourceFailure {
    pub code: FsErrorCode,
    pub message: String,
}

/// `FsMoveOutcome`; `source_failure` is `None` exactly when `sourceDeleted` is true.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsMoveOutcome {
    pub source_before: Option<String>,
    pub destination: FsWriteOutcome,
    pub source_failure: Option<FsMoveSourceFailure>,
}

/// Options of `moveFile`.
#[derive(Debug, Default)]
pub struct FsMoveOptions<'a> {
    pub hunks: Option<&'a [PatchHunk]>,
    pub expected_source: Option<FsVersion>,
    pub expected_destination: Option<FsWriteIntent>,
}

/// `FS_ERROR_CODES`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FsErrorCode {
    NotFound,
    NotDirectory,
    NotText,
    NotRegularFile,
    TooLarge,
    PermissionDenied,
    SandboxDenied,
    IoError,
    StaleVersion,
    NotObserved,
    AmbiguousEdit,
    EditNotFound,
    Aborted,
    PatchMismatch,
    SameTarget,
    AlreadyExists,
}

impl FsErrorCode {
    pub const ALL: [FsErrorCode; 16] = [
        FsErrorCode::NotFound,
        FsErrorCode::NotDirectory,
        FsErrorCode::NotText,
        FsErrorCode::NotRegularFile,
        FsErrorCode::TooLarge,
        FsErrorCode::PermissionDenied,
        FsErrorCode::SandboxDenied,
        FsErrorCode::IoError,
        FsErrorCode::StaleVersion,
        FsErrorCode::NotObserved,
        FsErrorCode::AmbiguousEdit,
        FsErrorCode::EditNotFound,
        FsErrorCode::Aborted,
        FsErrorCode::PatchMismatch,
        FsErrorCode::SameTarget,
        FsErrorCode::AlreadyExists,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            FsErrorCode::NotFound => "FS_NOT_FOUND",
            FsErrorCode::NotDirectory => "FS_NOT_DIRECTORY",
            FsErrorCode::NotText => "FS_NOT_TEXT",
            FsErrorCode::NotRegularFile => "FS_NOT_REGULAR_FILE",
            FsErrorCode::TooLarge => "FS_TOO_LARGE",
            FsErrorCode::PermissionDenied => "FS_PERMISSION_DENIED",
            FsErrorCode::SandboxDenied => "FS_SANDBOX_DENIED",
            FsErrorCode::IoError => "FS_IO_ERROR",
            FsErrorCode::StaleVersion => "FS_STALE_VERSION",
            FsErrorCode::NotObserved => "FS_NOT_OBSERVED",
            FsErrorCode::AmbiguousEdit => "FS_AMBIGUOUS_EDIT",
            FsErrorCode::EditNotFound => "FS_EDIT_NOT_FOUND",
            FsErrorCode::Aborted => "FS_ABORTED",
            FsErrorCode::PatchMismatch => "FS_PATCH_MISMATCH",
            FsErrorCode::SameTarget => "FS_SAME_TARGET",
            FsErrorCode::AlreadyExists => "FS_ALREADY_EXISTS",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|candidate| candidate.as_str() == code)
    }
}

/// Typed filesystem error (`FsError`, a `HarnessError` named `FsError`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FsError {
    pub message: String,
    pub code: FsErrorCode,
}

impl FsError {
    pub fn new(message: impl Into<String>, code: FsErrorCode) -> Self {
        Self {
            message: message.into(),
            code,
        }
    }
}

impl std::fmt::Display for FsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// The errno-like facts `fsErrorFromErrno` classifies.
pub fn errno_code(error: &std::io::Error) -> Option<&'static str> {
    use std::io::ErrorKind;
    #[cfg(unix)]
    if let Some(raw) = error.raw_os_error() {
        return Some(match raw {
            libc::ENOENT => "ENOENT",
            libc::ENOTDIR => "ENOTDIR",
            libc::EACCES => "EACCES",
            libc::EPERM => "EPERM",
            libc::EISDIR => "EISDIR",
            libc::EEXIST => "EEXIST",
            _ => "EIO",
        });
    }
    #[cfg(windows)]
    if let Some(raw) = error.raw_os_error() {
        // libuv's Windows errno mapping for the codes the classifier names.
        return Some(match raw {
            2 | 3 | 15 | 53 | 67 | 123 | 161 | 1231 => "ENOENT",
            267 => "ENOTDIR",
            5 | 19 | 32 | 33 | 1920 => "EPERM",
            80 | 183 => "EEXIST",
            _ => match error.kind() {
                ErrorKind::PermissionDenied => "EACCES",
                _ => "EIO",
            },
        });
    }
    Some(match error.kind() {
        ErrorKind::NotFound => "ENOENT",
        ErrorKind::NotADirectory => "ENOTDIR",
        ErrorKind::PermissionDenied => "EACCES",
        ErrorKind::IsADirectory => "EISDIR",
        ErrorKind::AlreadyExists => "EEXIST",
        _ => "EIO",
    })
}

/// Node's `error.message` for an errno failure: `<CODE>: <description>, <syscall> '<path>'`.
pub fn node_error_message(error: &std::io::Error, syscall: &str, path: &str) -> String {
    let code = errno_code(error).unwrap_or("EIO");
    let description = match code {
        "ENOENT" => "no such file or directory".to_owned(),
        "ENOTDIR" => "not a directory".to_owned(),
        "EACCES" => "permission denied".to_owned(),
        "EPERM" => "operation not permitted".to_owned(),
        "EISDIR" => "illegal operation on a directory".to_owned(),
        "EEXIST" => "file already exists".to_owned(),
        _ => {
            let text = error.to_string();
            text.split(" (os error").next().unwrap_or(&text).to_lowercase()
        }
    };
    format!("{code}: {description}, {syscall} '{path}'")
}

/// `fsErrorFromErrno(operation, displayPath, error)`.
pub fn fs_error_from_errno(operation: &str, display_path: &str, error: &std::io::Error, syscall: &str, path: &str) -> FsError {
    let failure = format!("cannot {operation} \"{display_path}\"");
    match errno_code(error).unwrap_or("EIO") {
        "ENOENT" | "ENOTDIR" => FsError::new(format!("{failure}: not found"), FsErrorCode::NotFound),
        "EACCES" | "EPERM" => FsError::new(
            format!("{failure}: permission denied"),
            FsErrorCode::PermissionDenied,
        ),
        "EISDIR" => FsError::new(
            format!("{failure}: not a regular file"),
            FsErrorCode::NotRegularFile,
        ),
        _ => FsError::new(
            format!("{failure}: {}", node_error_message(error, syscall, path)),
            FsErrorCode::IoError,
        ),
    }
}

/// The per-call policy a sandboxing backend fences a mutation by
/// (`SandboxExecutionPolicy` of dsh-sandbox), from the permissions port.
pub use crate::plugins::permissions::sandbox::{SandboxExecutionPolicy, SandboxMode};

/// Decoded text chunks of `streamText`; chunk boundaries carry no meaning.
pub type TextChunks = Box<dyn Iterator<Item = Result<String, FsError>> + Send>;

/// Invalidation callback of `watch`; `Some(message)` reports an error.
pub type WatchCallback = Arc<dyn Fn(Option<String>) + Send + Sync>;

/// Closes an initialized watcher.
pub type WatchClose = Box<dyn FnOnce() -> Result<(), String> + Send>;

/// Whether a cancellation signal fired.
pub fn aborted(signal: Option<&Signal>) -> bool {
    signal.is_some_and(|signal| *signal.borrow())
}

/// The abstract filesystem provider (`FileSystem`).
pub trait FileSystem: Send + Sync {
    /// Observe one file or a directory's direct entries.
    fn watch(
        &self,
        _target: &FsTarget,
        _changed: WatchCallback,
        signal: Option<&Signal>,
    ) -> Result<WatchClose, FsError> {
        if aborted(signal) {
            return Err(FsError::new("This operation was aborted", FsErrorCode::Aborted));
        }
        Err(FsError::new(
            "Filesystem watching is not supported by this provider.",
            FsErrorCode::IoError,
        ))
    }

    /// The sandbox mode this backend enforces by default, or `None` when it never confines.
    fn sandbox_mode(&self) -> Option<SandboxMode> {
        None
    }

    fn resolve(&self, path: &str, cwd: Option<&str>, signal: Option<&Signal>) -> Result<FsTarget, FsError>;

    fn process_path(&self, target: &FsTarget) -> String;

    fn process_path_from_host_path(&self, _host_path: &str) -> Option<String> {
        None
    }

    fn file_url(&self, target: &FsTarget) -> String;

    fn contains(&self, parent: &FsTarget, child: &FsTarget) -> bool;

    fn stat(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<Option<FsInfo>, FsError>;

    fn lstat(&self, path: &str, cwd: Option<&str>, signal: Option<&Signal>) -> Result<Option<FsPathInfo>, FsError>;

    fn read_text(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<String, FsError>;

    fn stream_text(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<TextChunks, FsError>;

    fn read_bytes(&self, target: &FsTarget, signal: Option<&Signal>, max_bytes: u64) -> Result<Vec<u8>, FsError>;

    fn read_byte_range(
        &self,
        target: &FsTarget,
        offset: u64,
        length: u64,
        signal: Option<&Signal>,
    ) -> Result<Vec<u8>, FsError>;

    fn list_dir(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<Vec<FsDirEntry>, FsError>;

    fn write_text(
        &self,
        target: &FsTarget,
        content: &str,
        expected: Option<&FsWriteIntent>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsWriteOutcome, FsError>;

    fn write_bytes(
        &self,
        _target: &FsTarget,
        _data: &[u8],
        _expected: Option<&FsWriteIntent>,
        _signal: Option<&Signal>,
        _sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsWriteBytesOutcome, FsError> {
        Err(FsError::new(
            "This filesystem provider cannot write bytes.",
            FsErrorCode::IoError,
        ))
    }

    fn edit_text(
        &self,
        target: &FsTarget,
        edit: &FsEditRequest,
        expected: Option<&FsVersion>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsEditOutcome, FsError>;

    fn patch_text(
        &self,
        target: &FsTarget,
        hunks: &[PatchHunk],
        expected: Option<&FsVersion>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsEditOutcome, FsError>;

    fn delete_file(
        &self,
        target: &FsTarget,
        expected: Option<&FsVersion>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsDeleteOutcome, FsError>;

    fn move_file(
        &self,
        source: &FsTarget,
        destination: &FsTarget,
        options: &FsMoveOptions<'_>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsMoveOutcome, FsError>;
}

/// The value provided under the `fs` service name.
pub struct FsService(pub Arc<dyn FileSystem>);

impl std::ops::Deref for FsService {
    type Target = dyn FileSystem;
    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub(super) struct Opaque;
impl ServiceBridge for Opaque {}

/// The opaque tool-execution context the `fs/*` events carry (the original's `exec`).
#[derive(Clone, Default)]
pub struct FsActor {
    pub agent: Option<AgentRef>,
    pub call_id: Option<String>,
    pub tool_name: Option<String>,
}

/// `next()` of a waterfall listener.
pub type Next<'a, T> = &'a dyn Fn() -> Result<Option<T>, FsError>;

/// A waterfall listener deciding one guard.
pub type IntentListener<T> =
    dyn Fn(&FsTarget, &FsActor, Next<'_, T>) -> Result<Option<T>, FsError> + Send + Sync;

/// `fs/write-intent`.
pub struct WriteIntentEvent;
impl Event for WriteIntentEvent {
    const NAME: &'static str = "fs/write-intent";
    type Listener = IntentListener<FsWriteIntent>;
}

/// `fs/edit-intent`.
pub struct EditIntentEvent;
impl Event for EditIntentEvent {
    const NAME: &'static str = "fs/edit-intent";
    type Listener = IntentListener<FsVersion>;
}

/// `fs/delete-intent`.
pub struct DeleteIntentEvent;
impl Event for DeleteIntentEvent {
    const NAME: &'static str = "fs/delete-intent";
    type Listener = IntentListener<FsVersion>;
}

/// `fs/observed`.
pub struct ObservedEvent;
impl Event for ObservedEvent {
    const NAME: &'static str = "fs/observed";
    type Listener = dyn Fn(&FsTarget, &FsObservation, &FsActor) -> Result<(), FsError> + Send + Sync;
}

fn waterfall<T>(
    listeners: &[Arc<IntentListener<T>>],
    target: &FsTarget,
    actor: &FsActor,
    last: &dyn Fn() -> Result<Option<T>, FsError>,
) -> Result<Option<T>, FsError> {
    match listeners.split_first() {
        None => last(),
        Some((first, rest)) => first(target, actor, &|| waterfall(rest, target, actor, last)),
    }
}

/// `ctx.waterfall('fs/write-intent', target, exec, last)`.
pub fn write_intent(
    ctx: &Context,
    target: &FsTarget,
    actor: &FsActor,
    last: &dyn Fn() -> Result<Option<FsWriteIntent>, FsError>,
) -> Result<Option<FsWriteIntent>, FsError> {
    waterfall(&ctx.listeners::<WriteIntentEvent>(), target, actor, last)
}

/// `ctx.waterfall('fs/edit-intent', target, exec, () => undefined)`.
pub fn edit_intent(ctx: &Context, target: &FsTarget, actor: &FsActor) -> Result<Option<FsVersion>, FsError> {
    waterfall(&ctx.listeners::<EditIntentEvent>(), target, actor, &|| Ok(None))
}

/// `ctx.waterfall('fs/delete-intent', target, exec, () => undefined)`.
pub fn delete_intent(ctx: &Context, target: &FsTarget, actor: &FsActor) -> Result<Option<FsVersion>, FsError> {
    waterfall(&ctx.listeners::<DeleteIntentEvent>(), target, actor, &|| Ok(None))
}

/// `ctx.emit('fs/observed', target, observation, exec)`; a throwing listener fails the call.
pub fn observed(
    ctx: &Context,
    target: &FsTarget,
    observation: &FsObservation,
    actor: &FsActor,
) -> Result<(), FsError> {
    for listener in ctx.listeners::<ObservedEvent>() {
        listener(target, observation, actor)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn errno(raw: i32) -> std::io::Error {
        std::io::Error::from_raw_os_error(raw)
    }

    // packages/fs/fs/tests/errno.spec.ts
    #[cfg(unix)]
    #[test]
    fn classifies_errno_failures_like_the_original() {
        let cases = [
            (libc::ENOENT, FsErrorCode::NotFound, "cannot read \"/x\": not found"),
            (libc::ENOTDIR, FsErrorCode::NotFound, "cannot read \"/x\": not found"),
            (libc::EACCES, FsErrorCode::PermissionDenied, "cannot read \"/x\": permission denied"),
            (libc::EPERM, FsErrorCode::PermissionDenied, "cannot read \"/x\": permission denied"),
            (libc::EISDIR, FsErrorCode::NotRegularFile, "cannot read \"/x\": not a regular file"),
        ];
        for (raw, code, message) in cases {
            let error = fs_error_from_errno("read", "/x", &errno(raw), "open", "/x");
            assert_eq!(error, FsError::new(message, code));
        }
        let other = fs_error_from_errno("read", "/x", &errno(libc::EIO), "read", "/x");
        assert_eq!(other.code, FsErrorCode::IoError);
        assert!(other.message.starts_with("cannot read \"/x\": EIO: "), "{}", other.message);
    }

    #[test]
    fn error_codes_round_trip() {
        for code in FsErrorCode::ALL {
            assert_eq!(FsErrorCode::parse(code.as_str()), Some(code));
        }
        assert_eq!(FsErrorCode::ALL.len(), 16);
    }
}
