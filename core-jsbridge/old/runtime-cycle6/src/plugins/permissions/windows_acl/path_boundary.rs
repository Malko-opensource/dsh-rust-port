//! Canonical directory-boundary checks for the workspace and private-temp
//! capabilities (packages/sandbox/sandbox-windows-acl/src/path-boundary.ts).
use super::error::{AclError, AclResult};
use std::path::{Component, Path, PathBuf};

/// `realpathSync.native`, for comparison only. On Windows `std::fs::canonicalize`
/// always answers in the verbatim namespace (`\\?\C:\..`, `\\?\UNC\..`), so
/// two physical paths compare with the same prefix spelling. (`dunce` strips
/// the prefix only when the result is short enough to spell without it,
/// which would put a long descendant in a different namespace from its root.)
fn real(path: &str) -> AclResult<PathBuf> {
    std::fs::canonicalize(path).map_err(|error| AclError::message(format!("{error}: {path}")))
}

fn components(path: &Path) -> Vec<String> {
    path.components()
        .filter(|component| !matches!(component, Component::CurDir))
        .map(|component| {
            let text = component.as_os_str().to_string_lossy().into_owned();
            // `path.relative` compares case-insensitively on win32.
            if cfg!(windows) {
                text.to_lowercase()
            } else {
                text
            }
        })
        .collect()
}

/// Whether `root` is the same canonical directory as `candidate` or contains it.
fn contains_directory(root: &str, candidate: &str) -> AclResult<bool> {
    let root = components(&real(root)?);
    let candidate = components(&real(candidate)?);
    Ok(candidate.len() >= root.len() && candidate[..root.len()] == root[..])
}

/// Whether a temp parent is inside the workspace (`isTempRootInsideWorkspace`).
pub fn is_temp_root_inside_workspace(workspace_root: &str, temp_root: &str) -> AclResult<bool> {
    contains_directory(workspace_root, temp_root)
}

/// Reject a temp parent inside the workspace (`assertTempRootOutsideWorkspace`).
pub fn assert_temp_root_outside_workspace(workspace_root: &str, temp_root: &str) -> AclResult<()> {
    if is_temp_root_inside_workspace(workspace_root, temp_root)? {
        return Err(AclError::message(format!(
            "Windows ACL temp root must be outside the workspace: workspace={workspace_root}; temp={temp_root}"
        )));
    }
    Ok(())
}

/// Reject overlap between a private temp directory and any writable
/// directory, in either direction (`assertPrivateTempDisjoint`).
pub fn assert_private_temp_disjoint(writable_dirs: &[String], temp_dir: &str) -> AclResult<()> {
    for writable in writable_dirs {
        if contains_directory(writable, temp_dir)? || contains_directory(temp_dir, writable)? {
            return Err(AclError::message(format!(
                "AclSandbox private temp directory must be disjoint from writable directories: writable={writable}; temp={temp_dir}"
            )));
        }
    }
    Ok(())
}
