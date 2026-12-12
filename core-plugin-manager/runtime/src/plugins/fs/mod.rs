//! The filesystem area: `@deepseek-ai/dsh-fs` (service vocabulary and
//! events), `dsh-fs-local`, `dsh-fs-observation-policy`, `dsh-tool-fs`,
//! `dsh-tool-fs-search` and `dsh-tool-str-replace-editor`. `dsh-fs-patch` is
//! the existing `crate::fs_patch` port. `dsh-fs-sandbox` is [`fs_sandbox`].
pub mod diff;
pub mod fs_sandbox;
pub mod local;
pub mod observation;
mod patch;
pub mod paths;
pub mod read_image;
pub mod read_render;
pub mod sandbox;
pub mod schema;
pub mod search;
pub mod service;
pub mod str_replace;
pub mod tool_fs;
#[cfg(unix)]
pub mod watch;

use crate::plugin_host::fiber::Plugin;
use crate::plugins::FnPlugin;
use serde_json::Value;
use std::sync::Arc;

fn apply_fs_local(ctx: &crate::plugin_host::Context, config: Value) -> Result<(), String> {
    let config = local::LocalConfig::parse(&config)?;
    let fs = service::FsService(Arc::new(local::LocalFileSystem::new(config)));
    ctx.provide("fs", Arc::new(fs), Some(Arc::new(service::Opaque)))?;
    Ok(())
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    let plugin = match name {
        "@deepseek-ai/dsh-fs-local" => FnPlugin {
            name: "@deepseek-ai/dsh-fs-local",
            inject: &[],
            apply: apply_fs_local,
        },
        "@deepseek-ai/dsh-fs-sandbox" => FnPlugin {
            name: "@deepseek-ai/dsh-fs-sandbox",
            inject: &["sandboxPolicy"],
            apply: fs_sandbox::apply,
        },
        "@deepseek-ai/dsh-fs-observation-policy" => FnPlugin {
            name: "@deepseek-ai/dsh-fs-observation-policy",
            inject: &[],
            apply: observation::apply,
        },
        "@deepseek-ai/dsh-tool-fs" => FnPlugin {
            name: "@deepseek-ai/dsh-tool-fs",
            inject: &["tools", "fs", "systemPrompt", "workingDirectory"],
            apply: tool_fs::apply,
        },
        "@deepseek-ai/dsh-tool-fs-search" => FnPlugin {
            name: "@deepseek-ai/dsh-tool-fs-search",
            inject: &["tools", "systemPrompt", "subprocess", "workingDirectory"],
            apply: search::apply,
        },
        "@deepseek-ai/dsh-tool-str-replace-editor" => FnPlugin {
            name: "@deepseek-ai/dsh-tool-str-replace-editor",
            inject: &["tools", "fs"],
            apply: str_replace::apply,
        },
        _ => return None,
    };
    Some(Arc::new(plugin))
}

/// Where test directories go: `DSH_FS_TEST_TMP` when set, else
/// [`outside_temp_workspace_parent`]. Either way the directory must lie
/// outside the automatic temporary write grants, so containment denials are
/// meaningful (scripts/snapshot-workspace-parent.ts).
#[cfg(test)]
pub(crate) fn test_scratch() -> std::path::PathBuf {
    let parent = std::env::var_os("DSH_FS_TEST_TMP")
        .map_or_else(outside_temp_workspace_parent, std::path::PathBuf::from);
    assert_workspace_outside_temp(&parent);
    parent
}

/// `outsideTempWorkspaceParent(tmpdir(), homedir())`: a writable sibling
/// parent of the temp directory, or home when that parent is a filesystem
/// root, lies inside `/tmp`, the temp directory is `/tmp` itself, or the
/// parent is not writable.
#[cfg(test)]
pub(crate) fn outside_temp_workspace_parent() -> std::path::PathBuf {
    use crate::plugins::permissions::sandbox::canonical_path;
    use std::path::{Path, PathBuf};
    let home = || PathBuf::from(paths::homedir());
    let temporary = PathBuf::from(canonical_path(&std::env::temp_dir().to_string_lossy()));
    let system = PathBuf::from(canonical_path("/tmp"));
    let Some(parent) = temporary.parent().map(Path::to_path_buf) else {
        return home();
    };
    if temporary == system || parent.parent().is_none() || parent.starts_with(&system) {
        return home();
    }
    #[cfg(unix)]
    let writable = {
        use std::os::unix::ffi::OsStrExt;
        let c = std::ffi::CString::new(parent.as_os_str().as_bytes()).unwrap();
        if unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0 {
            Ok(())
        } else {
            Err(std::io::Error::last_os_error())
        }
    };
    // Node's `access(W_OK)` on Windows checks the read-only attribute.
    #[cfg(windows)]
    let writable = std::fs::metadata(&parent).and_then(|m| {
        if m.permissions().readonly() {
            Err(std::io::Error::from_raw_os_error(5))
        } else {
            Ok(())
        }
    });
    match writable {
        Ok(()) => parent,
        Err(error) if matches!(service::errno_code(&error), Some("EACCES" | "EPERM" | "EROFS")) => home(),
        Err(error) => panic!("outsideTempWorkspaceParent: {error}"),
    }
}

/// `assertWorkspaceOutsideTemp(cwd)`.
#[cfg(test)]
pub(crate) fn assert_workspace_outside_temp(cwd: &std::path::Path) {
    use crate::plugins::permissions::sandbox::{canonical_path, writable_roots, SandboxExecutionPolicy, SandboxMode};
    let path = std::path::PathBuf::from(canonical_path(&cwd.to_string_lossy()));
    let policy = SandboxExecutionPolicy {
        mode: SandboxMode::WorkspaceWrite,
        workspace_root: "/tmp".into(),
        additional_writable_roots: None,
        session_id: None,
    };
    for root in writable_roots(&policy).unwrap() {
        assert!(
            !path.starts_with(&root),
            "snapshot workspace {} must be outside temporary writable root {root}",
            cwd.display()
        );
    }
}

/// The end-to-end cases run on every platform; the cases whose recorded
/// texts carry POSIX paths (snapshots recorded on darwin) or that need
/// symlinks are `cfg(unix)`. The Windows provider has its own cases in
/// `local::tests`.
#[cfg(test)]
mod tests;
