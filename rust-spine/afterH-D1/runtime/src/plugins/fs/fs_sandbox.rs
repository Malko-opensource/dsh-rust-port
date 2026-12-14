//! `@deepseek-ai/dsh-fs-sandbox` (packages/fs/fs-sandbox): the
//! sandbox-enforcing `fs` provider. It is the local provider for every read
//! and storage mechanic, plus a per-call policy fence on all six mutations
//! (`writeText`, `writeBytes`, `editText`, `patchText`, `deleteFile`,
//! `moveFile`): `read-only` denies, `workspace-write` re-resolves the target
//! and requires containment under a writable root, `danger-full-access`
//! delegates unfenced. A denial is the structured `FS_SANDBOX_DENIED`.
//!
//! Design note (original 841f76d → Rust): the original subclasses
//! `LocalFileSystem`; here [`SandboxedFileSystem`] wraps one and delegates.
//! The policy comes from the permissions port's `SandboxPolicyService`
//! (`ctx.sandboxPolicy`) and `sandbox::writable_roots`, used as a contract.
//! `writableRoots` throws a `SandboxError` (`SANDBOX_INVALID_ROOT`) through
//! the filesystem call in the original; it is carried as [`FsError::foreign`].
use super::local::{LocalConfig, LocalFileSystem};
use super::paths;
use super::service::*;
use crate::fs_patch::PatchHunk;
use crate::plugin_host::registries::Signal;
use crate::plugin_host::Context;
use crate::plugins::permissions::sandbox::{writable_roots, SandboxError};
use crate::plugins::permissions::sandbox_policy::SandboxPolicyService;
use std::sync::Arc;

// ------------------------------------------------------------ containment.ts

fn is_missing(error: &std::io::Error) -> bool {
    matches!(errno_code(error), Some("ENOENT" | "ENOTDIR"))
}

fn comparable_path(path: &str, case_sensitive: bool) -> String {
    if case_sensitive {
        path.to_owned()
    } else {
        path.to_lowercase()
    }
}

fn is_lexically_under(path: &str, root: &str, case_sensitive: bool) -> bool {
    let target = comparable_path(path, case_sensitive);
    let root = comparable_path(root, case_sensitive);
    if target == root {
        return true;
    }
    let sep = paths::sep();
    let prefix = if root.ends_with(sep) { root } else { format!("{root}{sep}") };
    target.starts_with(&prefix)
}

/// `stat(path, { bigint: true })` reduced to `(dev, ino)`, or `None` when
/// missing. Both come from the local provider's one-source stat (one open
/// handle on Windows); a failed identity query is an error, never a match.
fn stat_if_present(path: &str) -> Result<Option<(String, String)>, FsError> {
    match super::local::stat_entry(std::path::Path::new(path), true) {
        Ok(super::local::Stat { version, .. }) => {
            let mut fields = version.split(':');
            let dev = fields.next().unwrap_or_default().to_owned();
            let ino = fields.next().unwrap_or_default().to_owned();
            Ok(Some((dev, ino)))
        }
        Err(error) if is_missing(&error) => Ok(None),
        Err(error) => Err(fs_error_from_errno("stat", path, &error, "stat", path)),
    }
}

/// `isPathUnder(path, root, caseSensitive)`.
pub fn is_path_under(path: &str, root: &str, case_sensitive: bool) -> Result<bool, FsError> {
    if is_lexically_under(path, root, case_sensitive) {
        return Ok(true);
    }
    let Some(root_info) = stat_if_present(root)? else {
        return Ok(false);
    };
    let mut ancestor = path.to_owned();
    loop {
        if stat_if_present(&ancestor)?.is_some_and(|info| info == root_info) {
            return Ok(true);
        }
        let parent = paths::dirname(&ancestor);
        if parent == ancestor {
            return Ok(false);
        }
        ancestor = parent;
    }
}

/// The host default of `caseSensitive` (`process.platform !== 'win32'`).
pub const HOST_CASE_SENSITIVE: bool = !paths::WINDOWS;

// ------------------------------------------------------------------ index.ts

fn sandbox_error(error: SandboxError) -> FsError {
    FsError::foreign(error.message, error.name, error.code)
}

/// `SandboxedFileSystem`.
pub struct SandboxedFileSystem {
    local: LocalFileSystem,
    policy: Arc<SandboxPolicyService>,
    default_mode: SandboxMode,
}

impl SandboxedFileSystem {
    pub fn new(config: LocalConfig, policy: Arc<SandboxPolicyService>) -> Self {
        let default_mode = policy.default_mode;
        Self {
            local: LocalFileSystem::new(config),
            policy,
            default_mode,
        }
    }

    /// `checkedTarget(target, sandboxPolicy)`.
    fn checked_target(&self, target: &FsTarget, sandbox_policy: Option<&SandboxExecutionPolicy>) -> Result<FsTarget, FsError> {
        let fallback;
        let policy = match sandbox_policy {
            Some(policy) => policy,
            None => {
                fallback = self.policy.resolve(None, None).map_err(sandbox_error)?;
                &fallback
            }
        };
        match policy.mode {
            SandboxMode::DangerFullAccess => return Ok(target.clone()),
            SandboxMode::ReadOnly => {
                return Err(FsError::new(
                    format!("cannot write \"{}\": file access denied under read-only mode", target.display_path),
                    FsErrorCode::SandboxDenied,
                ))
            }
            SandboxMode::WorkspaceWrite => {}
        }
        let fresh = self.local.resolve(&target.display_path, None, None)?;
        for root in writable_roots(policy).map_err(sandbox_error)? {
            if is_path_under(&fresh.target_key, &root, HOST_CASE_SENSITIVE)? {
                return Ok(fresh);
            }
        }
        Err(FsError::new(
            format!("cannot write \"{}\": file access denied under workspace-write mode", target.display_path),
            FsErrorCode::SandboxDenied,
        ))
    }
}

impl FileSystem for SandboxedFileSystem {
    fn watch(&self, target: &FsTarget, changed: WatchCallback, signal: Option<&Signal>) -> Result<WatchClose, FsError> {
        self.local.watch(target, changed, signal)
    }

    fn sandbox_mode(&self) -> Option<SandboxMode> {
        Some(self.default_mode)
    }

    fn resolve(&self, path: &str, cwd: Option<&str>, signal: Option<&Signal>) -> Result<FsTarget, FsError> {
        self.local.resolve(path, cwd, signal)
    }

    fn process_path(&self, target: &FsTarget) -> String {
        self.local.process_path(target)
    }

    fn process_path_from_host_path(&self, host_path: &str) -> Option<String> {
        self.local.process_path_from_host_path(host_path)
    }

    fn file_url(&self, target: &FsTarget) -> String {
        self.local.file_url(target)
    }

    fn contains(&self, parent: &FsTarget, child: &FsTarget) -> bool {
        self.local.contains(parent, child)
    }

    fn stat(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<Option<FsInfo>, FsError> {
        self.local.stat(target, signal)
    }

    fn lstat(&self, path: &str, cwd: Option<&str>, signal: Option<&Signal>) -> Result<Option<FsPathInfo>, FsError> {
        self.local.lstat(path, cwd, signal)
    }

    fn read_text(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<String, FsError> {
        self.local.read_text(target, signal)
    }

    fn stream_text(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<TextChunks, FsError> {
        self.local.stream_text(target, signal)
    }

    fn read_bytes(&self, target: &FsTarget, signal: Option<&Signal>, max_bytes: u64) -> Result<Vec<u8>, FsError> {
        self.local.read_bytes(target, signal, max_bytes)
    }

    fn read_byte_range(&self, target: &FsTarget, offset: u64, length: u64, signal: Option<&Signal>) -> Result<Vec<u8>, FsError> {
        self.local.read_byte_range(target, offset, length, signal)
    }

    fn list_dir(&self, target: &FsTarget, signal: Option<&Signal>) -> Result<Vec<FsDirEntry>, FsError> {
        self.local.list_dir(target, signal)
    }

    fn write_text(
        &self,
        target: &FsTarget,
        content: &str,
        expected: Option<&FsWriteIntent>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsWriteOutcome, FsError> {
        let checked = self.checked_target(target, sandbox_policy)?;
        self.local.write_text(&checked, content, expected, signal, None)
    }

    fn write_bytes(
        &self,
        target: &FsTarget,
        data: &[u8],
        expected: Option<&FsWriteIntent>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsWriteBytesOutcome, FsError> {
        let checked = self.checked_target(target, sandbox_policy)?;
        self.local.write_bytes(&checked, data, expected, signal, None)
    }

    fn edit_text(
        &self,
        target: &FsTarget,
        edit: &FsEditRequest,
        expected: Option<&FsVersion>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsEditOutcome, FsError> {
        let checked = self.checked_target(target, sandbox_policy)?;
        self.local.edit_text(&checked, edit, expected, signal, None)
    }

    fn patch_text(
        &self,
        target: &FsTarget,
        hunks: &[PatchHunk],
        expected: Option<&FsVersion>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsEditOutcome, FsError> {
        let checked = self.checked_target(target, sandbox_policy)?;
        self.local.patch_text(&checked, hunks, expected, signal, None)
    }

    fn delete_file(
        &self,
        target: &FsTarget,
        expected: Option<&FsVersion>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsDeleteOutcome, FsError> {
        let checked = self.checked_target(target, sandbox_policy)?;
        self.local.delete_file(&checked, expected, signal, None)
    }

    fn move_file(
        &self,
        source: &FsTarget,
        destination: &FsTarget,
        options: &FsMoveOptions<'_>,
        signal: Option<&Signal>,
        sandbox_policy: Option<&SandboxExecutionPolicy>,
    ) -> Result<FsMoveOutcome, FsError> {
        let checked_source = self.checked_target(source, sandbox_policy)?;
        let checked_destination = self.checked_target(destination, sandbox_policy)?;
        self.local.move_file(&checked_source, &checked_destination, options, signal, None)
    }
}

/// `apply(ctx, config)`: `inject = ['sandboxPolicy']`, provides `fs`.
pub fn apply(ctx: &Context, config: serde_json::Value) -> Result<(), String> {
    let config = LocalConfig::parse(&config)?;
    let policy = ctx
        .get::<SandboxPolicyService>("sandboxPolicy")
        .ok_or_else(|| "fs-sandbox: ctx.sandboxPolicy is missing".to_owned())?;
    let fs = FsService(Arc::new(SandboxedFileSystem::new(config, policy)));
    ctx.provide("fs", Arc::new(fs), Some(Arc::new(Opaque)))?;
    Ok(())
}
