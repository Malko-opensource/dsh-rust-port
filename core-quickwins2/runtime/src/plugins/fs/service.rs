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
use crate::plugin_host::{BoxFuture, Context, Event, ServiceBridge};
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
    /// Set when the original throws a non-`FsError` through a filesystem
    /// call (fs-sandbox lets `writableRoots`' `SandboxError` escape): its
    /// `{name, code}`. `code` is then `FS_IO_ERROR` and is not observable.
    pub foreign: Option<ForeignError>,
}

/// The `{name, code}` of a non-`FsError` harness error carried through `FsError`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ForeignError {
    pub name: &'static str,
    pub code: &'static str,
}

impl FsError {
    pub fn new(message: impl Into<String>, code: FsErrorCode) -> Self {
        Self {
            message: message.into(),
            code,
            foreign: None,
        }
    }

    /// A non-`FsError` harness error thrown through the filesystem seam.
    pub fn foreign(message: impl Into<String>, name: &'static str, code: &'static str) -> Self {
        Self {
            message: message.into(),
            code: FsErrorCode::IoError,
            foreign: Some(ForeignError { name, code }),
        }
    }
}

impl std::fmt::Display for FsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

/// An OS failure whose errno-style `code` and `message` are already final,
/// as fs-local's `win32Error(syscall, win32Code, path)` builds them
/// (`<syscall> <CODE> (Win32 <n>): <path>`).
#[derive(Debug)]
pub struct PresetErrno {
    pub code: &'static str,
    pub message: String,
}

impl std::fmt::Display for PresetErrno {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for PresetErrno {}

impl PresetErrno {
    /// The `io::Error` carrying this preset.
    pub fn into_io(self, kind: std::io::ErrorKind) -> std::io::Error {
        std::io::Error::new(kind, self)
    }
}

fn preset(error: &std::io::Error) -> Option<&PresetErrno> {
    error.get_ref().and_then(|inner| inner.downcast_ref::<PresetErrno>())
}

/// libuv's `UV_ERRNO_MAP` descriptions (`uv_strerror`), by error name.
fn uv_description(name: &str) -> &'static str {
    match name {
        "E2BIG" => "argument list too long",
        "EACCES" => "permission denied",
        "EADDRINUSE" => "address already in use",
        "EADDRNOTAVAIL" => "address not available",
        "EAFNOSUPPORT" => "address family not supported",
        "EAGAIN" => "resource temporarily unavailable",
        "EALREADY" => "connection already in progress",
        "EBADF" => "bad file descriptor",
        "EBUSY" => "resource busy or locked",
        "ECANCELED" => "operation canceled",
        "ECHARSET" => "invalid Unicode character",
        "ECONNABORTED" => "software caused connection abort",
        "ECONNREFUSED" => "connection refused",
        "ECONNRESET" => "connection reset by peer",
        "EDESTADDRREQ" => "destination address required",
        "EEXIST" => "file already exists",
        "EFAULT" => "bad address in system call argument",
        "EFBIG" => "file too large",
        "EHOSTUNREACH" => "host is unreachable",
        "EINTR" => "interrupted system call",
        "EINVAL" => "invalid argument",
        "EIO" => "i/o error",
        "EISCONN" => "socket is already connected",
        "EISDIR" => "illegal operation on a directory",
        "ELOOP" => "too many symbolic links encountered",
        "EMFILE" => "too many open files",
        "EMSGSIZE" => "message too long",
        "ENAMETOOLONG" => "name too long",
        "ENETDOWN" => "network is down",
        "ENETUNREACH" => "network is unreachable",
        "ENFILE" => "file table overflow",
        "ENOBUFS" => "no buffer space available",
        "ENODEV" => "no such device",
        "ENOENT" => "no such file or directory",
        "ENOMEM" => "not enough memory",
        "ENONET" => "machine is not on the network",
        "ENOPROTOOPT" => "protocol not available",
        "ENOSPC" => "no space left on device",
        "ENOSYS" => "function not implemented",
        "ENOTCONN" => "socket is not connected",
        "ENOTDIR" => "not a directory",
        "ENOTEMPTY" => "directory not empty",
        "ENOTSOCK" => "socket operation on non-socket",
        "ENOTSUP" => "operation not supported on socket",
        "EOVERFLOW" => "value too large for defined data type",
        "EPERM" => "operation not permitted",
        "EPIPE" => "broken pipe",
        "EPROTO" => "protocol error",
        "EPROTONOSUPPORT" => "protocol not supported",
        "EPROTOTYPE" => "protocol wrong type for socket",
        "ERANGE" => "result too large",
        "EROFS" => "read-only file system",
        "ESHUTDOWN" => "cannot send after transport endpoint shutdown",
        "ESPIPE" => "invalid seek",
        "ESRCH" => "no such process",
        "ETIMEDOUT" => "connection timed out",
        "ETXTBSY" => "text file is busy",
        "EXDEV" => "cross-device link not permitted",
        "EOF" => "end of file",
        "ENXIO" => "no such device or address",
        "EMLINK" => "too many links",
        "EHOSTDOWN" => "host is down",
        "EREMOTEIO" => "remote I/O error",
        "ENOTTY" => "inappropriate ioctl for device",
        "EFTYPE" => "inappropriate file type or format",
        "EILSEQ" => "illegal byte sequence",
        "ESOCKTNOSUPPORT" => "socket type not supported",
        "ENODATA" => "no data available",
        "EUNATCH" => "protocol driver not attached",
        "ENOEXEC" => "exec format error",
        _ => "unknown error",
    }
}

/// `uv_err_name` of a POSIX errno: the libuv names that map one-to-one to
/// the host errno; anything else is `UNKNOWN` (Node's `uvUnmappedError`).
#[cfg(unix)]
fn posix_errno_name(raw: i32) -> &'static str {
    let table: &[(i32, &'static str)] = &[
        (libc::E2BIG, "E2BIG"), (libc::EACCES, "EACCES"), (libc::EADDRINUSE, "EADDRINUSE"),
        (libc::EADDRNOTAVAIL, "EADDRNOTAVAIL"), (libc::EAFNOSUPPORT, "EAFNOSUPPORT"), (libc::EAGAIN, "EAGAIN"),
        (libc::EALREADY, "EALREADY"), (libc::EBADF, "EBADF"), (libc::EBUSY, "EBUSY"),
        (libc::ECANCELED, "ECANCELED"), (libc::ECONNABORTED, "ECONNABORTED"), (libc::ECONNREFUSED, "ECONNREFUSED"),
        (libc::ECONNRESET, "ECONNRESET"), (libc::EDESTADDRREQ, "EDESTADDRREQ"), (libc::EEXIST, "EEXIST"),
        (libc::EFAULT, "EFAULT"), (libc::EFBIG, "EFBIG"), (libc::EHOSTUNREACH, "EHOSTUNREACH"),
        (libc::EINTR, "EINTR"), (libc::EINVAL, "EINVAL"), (libc::EIO, "EIO"), (libc::EISCONN, "EISCONN"),
        (libc::EISDIR, "EISDIR"), (libc::ELOOP, "ELOOP"), (libc::EMFILE, "EMFILE"), (libc::EMSGSIZE, "EMSGSIZE"),
        (libc::ENAMETOOLONG, "ENAMETOOLONG"), (libc::ENETDOWN, "ENETDOWN"), (libc::ENETUNREACH, "ENETUNREACH"),
        (libc::ENFILE, "ENFILE"), (libc::ENOBUFS, "ENOBUFS"), (libc::ENODEV, "ENODEV"), (libc::ENOENT, "ENOENT"),
        (libc::ENOMEM, "ENOMEM"), (libc::ENOPROTOOPT, "ENOPROTOOPT"), (libc::ENOSPC, "ENOSPC"),
        (libc::ENOSYS, "ENOSYS"), (libc::ENOTCONN, "ENOTCONN"), (libc::ENOTDIR, "ENOTDIR"),
        (libc::ENOTEMPTY, "ENOTEMPTY"), (libc::ENOTSOCK, "ENOTSOCK"), (libc::ENOTSUP, "ENOTSUP"),
        (libc::EOVERFLOW, "EOVERFLOW"), (libc::EPERM, "EPERM"), (libc::EPIPE, "EPIPE"), (libc::EPROTO, "EPROTO"),
        (libc::EPROTONOSUPPORT, "EPROTONOSUPPORT"), (libc::EPROTOTYPE, "EPROTOTYPE"), (libc::ERANGE, "ERANGE"),
        (libc::EROFS, "EROFS"), (libc::ESHUTDOWN, "ESHUTDOWN"), (libc::ESPIPE, "ESPIPE"), (libc::ESRCH, "ESRCH"),
        (libc::ETIMEDOUT, "ETIMEDOUT"), (libc::ETXTBSY, "ETXTBSY"), (libc::EXDEV, "EXDEV"), (libc::ENXIO, "ENXIO"),
        (libc::EMLINK, "EMLINK"), (libc::EHOSTDOWN, "EHOSTDOWN"), (libc::ENOTTY, "ENOTTY"),
        (libc::EILSEQ, "EILSEQ"), (libc::ESOCKTNOSUPPORT, "ESOCKTNOSUPPORT"), (libc::ENODATA, "ENODATA"),
        (libc::ENOEXEC, "ENOEXEC"),
        #[cfg(target_os = "macos")]
        (libc::EFTYPE, "EFTYPE"),
        #[cfg(target_os = "linux")]
        (libc::ENONET, "ENONET"),
        #[cfg(target_os = "linux")]
        (libc::EREMOTEIO, "EREMOTEIO"),
        #[cfg(target_os = "linux")]
        (libc::EUNATCH, "EUNATCH"),
    ];
    table.iter().find(|(errno, _)| *errno == raw).map_or("UNKNOWN", |(_, name)| name)
}

/// libuv's `uv_translate_sys_error` (Win32 and `WSAE*` codes); anything
/// else is `UV_UNKNOWN`.
#[cfg(any(windows, test))]
fn win32_errno_name(raw: i32) -> &'static str {
    // libuv v1.51.0 src/win/error.c `uv_translate_sys_error`, case for case.
    match raw {
        10013 | 740 | 1920 => "EACCES",
        1227 | 10048 => "EADDRINUSE",
        10049 => "EADDRNOTAVAIL",
        10047 => "EAFNOSUPPORT",
        10035 | 232 => "EAGAIN",
        10037 => "EALREADY",
        1004 | 6 => "EBADF",
        33 | 231 | 32 => "EBUSY",
        995 | 10004 => "ECANCELED",
        1113 => "ECHARSET",
        1236 | 10053 => "ECONNABORTED",
        1225 | 10061 => "ECONNREFUSED",
        64 | 10054 => "ECONNRESET",
        183 | 80 => "EEXIST",
        998 | 10014 => "EFAULT",
        1232 | 10065 => "EHOSTUNREACH",
        122 | 13 | 87 | 1464 | 10022 | 10046 => "EINVAL",
        1102 | 1111 | 23 | 1166 | 1165 | 1393 | 1129 | 1101 | 31 | 1106 | 1117 | 1104 | 205 | 110 | 1103 | 156 => "EIO",
        10056 => "EISCONN",
        1921 => "ELOOP",
        4 | 10024 => "EMFILE",
        10040 => "EMSGSIZE",
        111 | 206 => "ENAMETOOLONG",
        1231 | 10051 => "ENETUNREACH",
        10055 => "ENOBUFS",
        161 | 267 | 203 | 2 | 123 | 15 | 4392 | 126 | 3 | 11001 | 11004 => "ENOENT",
        8 | 14 => "ENOMEM",
        82 | 112 | 277 | 1100 | 39 => "ENOSPC",
        2250 | 10057 => "ENOTCONN",
        145 => "ENOTEMPTY",
        10038 => "ENOTSOCK",
        50 => "ENOTSUP",
        109 => "EOF",
        5 | 1314 => "EPERM",
        230 | 233 | 10058 => "EPIPE",
        10043 => "EPROTONOSUPPORT",
        19 => "EROFS",
        121 | 10060 => "ETIMEDOUT",
        17 => "EXDEV",
        1 => "EISDIR",
        208 => "E2BIG",
        10044 => "ESOCKTNOSUPPORT",
        193 => "EFTYPE",
        _ => "UNKNOWN",
    }
}

/// The errno-style `code` of an OS failure, as Node reports it.
pub fn errno_code(error: &std::io::Error) -> Option<&'static str> {
    use std::io::ErrorKind;
    if let Some(preset) = preset(error) {
        return Some(preset.code);
    }
    #[cfg(unix)]
    if let Some(raw) = error.raw_os_error() {
        return Some(posix_errno_name(raw));
    }
    #[cfg(windows)]
    if let Some(raw) = error.raw_os_error() {
        return Some(win32_errno_name(raw));
    }
    Some(match error.kind() {
        ErrorKind::NotFound => "ENOENT",
        ErrorKind::NotADirectory => "ENOTDIR",
        ErrorKind::PermissionDenied => "EACCES",
        ErrorKind::IsADirectory => "EISDIR",
        ErrorKind::AlreadyExists => "EEXIST",
        ErrorKind::StorageFull => "ENOSPC",
        ErrorKind::DirectoryNotEmpty => "ENOTEMPTY",
        ErrorKind::ReadOnlyFilesystem => "EROFS",
        ErrorKind::CrossesDevices => "EXDEV",
        ErrorKind::InvalidInput => "EINVAL",
        ErrorKind::Interrupted => "EINTR",
        ErrorKind::ResourceBusy => "EBUSY",
        _ => "EIO",
    })
}

/// Node's `error.message` for an errno failure: `<CODE>: <description>, <syscall> '<path>'`
/// (`uvException`); a preset failure keeps its own message.
pub fn node_error_message(error: &std::io::Error, syscall: &str, path: &str) -> String {
    if let Some(preset) = preset(error) {
        return preset.message.clone();
    }
    let code = errno_code(error).unwrap_or("UNKNOWN");
    format!("{code}: {}, {syscall} '{path}'", uv_description(code))
}

/// `fsErrorFromErrno(operation, displayPath, error)`.
pub fn fs_error_from_errno(operation: &str, display_path: &str, error: &std::io::Error, syscall: &str, path: &str) -> FsError {
    fs_error_from_errno_message(operation, display_path, error, &node_error_message(error, syscall, path))
}

/// [`fs_error_from_errno`] with the thrown error's own `message` (a two-path
/// syscall's `... -> '<dest>'` included).
pub fn fs_error_from_errno_message(operation: &str, display_path: &str, error: &std::io::Error, message: &str) -> FsError {
    let failure = format!("cannot {operation} \"{display_path}\"");
    match errno_code(error).unwrap_or("UNKNOWN") {
        "ENOENT" | "ENOTDIR" => FsError::new(format!("{failure}: not found"), FsErrorCode::NotFound),
        "EACCES" | "EPERM" => FsError::new(
            format!("{failure}: permission denied"),
            FsErrorCode::PermissionDenied,
        ),
        "EISDIR" => FsError::new(
            format!("{failure}: not a regular file"),
            FsErrorCode::NotRegularFile,
        ),
        _ => FsError::new(format!("{failure}: {message}"), FsErrorCode::IoError),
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

/// What one intent listener (or the rest of the chain) settles to.
pub type IntentFuture<T> = BoxFuture<'static, Result<Option<T>, FsError>>;

/// `next()` of a waterfall listener: the rest of the chain, awaited.
pub type Next<T> = Box<dyn FnOnce() -> IntentFuture<T> + Send>;

/// A waterfall listener deciding one guard (`ctx.waterfall` awaits each
/// listener; a listener may await before or after `next()`).
pub type IntentListener<T> = dyn Fn(FsTarget, FsActor, Next<T>) -> IntentFuture<T> + Send + Sync;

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

/// `ctx.waterfall(name, target, exec, last)`: the listeners registered when
/// the call starts, first to last, each awaited; `last` ends the chain.
fn waterfall<T: Send + 'static>(
    listeners: Arc<[Arc<IntentListener<T>>]>,
    index: usize,
    target: FsTarget,
    actor: FsActor,
    last: Option<T>,
) -> IntentFuture<T> {
    let Some(listener) = listeners.get(index).cloned() else {
        return Box::pin(async move { Ok(last) });
    };
    let next: Next<T> = {
        let (target, actor) = (target.clone(), actor.clone());
        Box::new(move || waterfall(listeners, index + 1, target, actor, last))
    };
    listener(target, actor, next)
}

/// `ctx.waterfall('fs/write-intent', target, exec, () => last)`.
pub async fn write_intent(
    ctx: &Context,
    target: &FsTarget,
    actor: &FsActor,
    last: Option<FsWriteIntent>,
) -> Result<Option<FsWriteIntent>, FsError> {
    let listeners = ctx.listeners::<WriteIntentEvent>().into();
    waterfall(listeners, 0, target.clone(), actor.clone(), last).await
}

/// `ctx.waterfall('fs/edit-intent', target, exec, () => undefined)`.
pub async fn edit_intent(ctx: &Context, target: &FsTarget, actor: &FsActor) -> Result<Option<FsVersion>, FsError> {
    let listeners = ctx.listeners::<EditIntentEvent>().into();
    waterfall(listeners, 0, target.clone(), actor.clone(), None).await
}

/// `ctx.waterfall('fs/delete-intent', target, exec, () => undefined)`.
pub async fn delete_intent(ctx: &Context, target: &FsTarget, actor: &FsActor) -> Result<Option<FsVersion>, FsError> {
    let listeners = ctx.listeners::<DeleteIntentEvent>().into();
    waterfall(listeners, 0, target.clone(), actor.clone(), None).await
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
        assert_eq!(other.message, "cannot read \"/x\": EIO: i/o error, read '/x'");
        // Node's `uvException` names every libuv errno (no collapse into EIO).
        let full = fs_error_from_errno("write", "/x", &errno(libc::ENOSPC), "write", "/x");
        assert_eq!(full.message, "cannot write \"/x\": ENOSPC: no space left on device, write '/x'");
        let rofs = fs_error_from_errno("write", "/x", &errno(libc::EROFS), "open", "/x");
        assert_eq!(rofs.message, "cannot write \"/x\": EROFS: read-only file system, open '/x'");
        let unmapped = fs_error_from_errno("write", "/x", &errno(libc::EDQUOT), "write", "/x");
        assert_eq!(unmapped.message, "cannot write \"/x\": UNKNOWN: unknown error, write '/x'");
        let preset = PresetErrno { code: "EIO", message: "ReplaceFileW EIO (Win32 1175): C:\\x".into() }
            .into_io(std::io::ErrorKind::Other);
        let win = fs_error_from_errno("write", "C:\\x", &preset, "ReplaceFileW", "C:\\x");
        assert_eq!(win.message, "cannot write \"C:\\x\": ReplaceFileW EIO (Win32 1175): C:\\x");
        let denied = PresetErrno { code: "EACCES", message: "x".into() }.into_io(std::io::ErrorKind::PermissionDenied);
        assert_eq!(fs_error_from_errno("write", "/x", &denied, "s", "/x").code, FsErrorCode::PermissionDenied);
    }

    #[test]
    fn error_codes_round_trip() {
        for code in FsErrorCode::ALL {
            assert_eq!(FsErrorCode::parse(code.as_str()), Some(code));
        }
        assert_eq!(FsErrorCode::ALL.len(), 16);
    }
}

#[cfg(test)]
mod win32_errno_tests {
    /// Spot checks against libuv v1.51.0 src/win/error.c.
    #[test]
    fn win32_codes_follow_uv_translate_sys_error() {
        for (raw, name) in [
            (998, "EFAULT"), (111, "ENAMETOOLONG"), (232, "EAGAIN"), (53, "UNKNOWN"), (67, "UNKNOWN"),
            (5, "EPERM"), (1314, "EPERM"), (32, "EBUSY"), (267, "ENOENT"), (1, "EISDIR"), (112, "ENOSPC"),
            (740, "EACCES"), (230, "EPIPE"), (233, "EPIPE"), (109, "EOF"), (193, "EFTYPE"), (10013, "EACCES"),
            (0x7fff_ffff, "UNKNOWN"),
        ] {
            assert_eq!(super::win32_errno_name(raw), name, "{raw}");
        }
    }
}
