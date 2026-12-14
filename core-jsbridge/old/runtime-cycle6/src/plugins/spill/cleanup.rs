//! Startup cleanup of local spill roots (packages/spill/spill-local/src/cleanup.ts):
//! trusted-root resolution, prior default-root discovery, and the best-effort
//! sweep that deletes expired regular files and prunes emptied directories.
//!
//! Every filesystem and warning-sink failure is contained: the sweep never
//! fails. Symbolic links are never followed (`lstat` semantics through
//! [`std::fs::symlink_metadata`]).
use crate::plugins::fs::service::node_error_message;
use std::collections::HashMap;
use std::fs::Metadata;
use std::io;
use std::path::{Path, PathBuf};

/// A one-argument warning sink; the sweep's only side effect on failure.
pub type WarnFn<'a> = &'a (dyn Fn(&str) + Sync);

/// One root to sweep, and whether the root itself may be pruned once empty
/// (set for discovered prior-default roots, never for the active root).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SweepRoot {
    pub path: PathBuf,
    pub prune_when_empty: bool,
}

/// An existing trusted root resolved to one stable filesystem identity.
struct ResolvedRoot {
    path: PathBuf,
    identity: String,
}

/// Report a contained failure; a panicking sink is contained too
/// (`warnSafely`).
fn warn_safely(warn: WarnFn, message: &str) {
    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| warn(message)));
}

fn is_enoent(error: &io::Error) -> bool {
    error.kind() == io::ErrorKind::NotFound
}

fn is_enotempty(error: &io::Error) -> bool {
    #[cfg(unix)]
    if error.raw_os_error() == Some(libc::ENOTEMPTY) {
        return true;
    }
    error.kind() == io::ErrorKind::DirectoryNotEmpty
}

/// `String(error)` of a Node errno failure.
pub(crate) fn error_text(error: &io::Error, syscall: &str, path: &Path) -> String {
    format!(
        "Error: {}",
        node_error_message(error, syscall, &path.to_string_lossy())
    )
}

/// `DEFAULT_ROOT_RE`: `dsh-spill-` plus exactly six ASCII alphanumerics.
fn is_default_root_name(name: &str) -> bool {
    name.strip_prefix(super::local::DEFAULT_ROOT_PREFIX)
        .is_some_and(|rest| rest.len() == 6 && rest.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// `SESSION_DIR_RE`: `session-` plus exactly twelve lowercase hex digits.
fn is_session_dir_name(name: &str) -> bool {
    name.strip_prefix("session-").is_some_and(|rest| {
        rest.len() == 12 && rest.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

#[cfg(unix)]
fn euid() -> u32 {
    // SAFETY: geteuid has no preconditions and cannot fail.
    unsafe { libc::geteuid() }
}

/// Whether another local OS user cannot replace children of this directory.
fn is_trusted_directory(stats: &Metadata) -> bool {
    if !stats.is_dir() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        stats.uid() == euid() && stats.mode() & 0o022 == 0
    }
    #[cfg(not(unix))]
    true
}

/// Stable identity for de-duplicating aliases of one root.
#[allow(unused_variables)]
fn root_identity(path: &Path, stats: &Metadata) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        format!("{}:{}", stats.dev(), stats.ino())
    }
    #[cfg(not(unix))]
    path.to_string_lossy().to_lowercase()
}

/// No ancestor lets another local user replace the selected child; a sticky
/// writable ancestor is safe when the child belongs to the current user.
#[allow(unused_variables)]
fn has_protected_ancestors(path: &Path) -> io::Result<bool> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let current = euid();
        let mut child = path.to_path_buf();
        let mut child_stats = std::fs::symlink_metadata(&child)?;
        loop {
            let Some(parent) = child.parent().map(Path::to_path_buf) else {
                return Ok(true);
            };
            if parent.as_os_str().is_empty() {
                return Ok(true);
            }
            let stats = std::fs::symlink_metadata(&parent)?;
            if !stats.is_dir() {
                return Ok(false);
            }
            let writable_by_others = stats.mode() & 0o022 != 0;
            let sticky = stats.mode() & 0o1000 != 0;
            if writable_by_others && !sticky {
                return Ok(false);
            }
            if writable_by_others && child_stats.uid() != current {
                return Ok(false);
            }
            child = parent;
            child_stats = stats;
        }
    }
    #[cfg(not(unix))]
    Ok(true)
}

/// `resolveRoot`: the trusted canonical root, or `None` when it is absent or
/// unsafe. A configured root may be a symlink; discovery passes `false`.
fn resolve_root(path: &Path, allow_symlink: bool, warn: WarnFn) -> Option<ResolvedRoot> {
    let initial = match std::fs::symlink_metadata(path) {
        Ok(stats) => stats,
        Err(error) => {
            if !is_enoent(&error) {
                warn_safely(
                    warn,
                    &format!(
                        "spill-local: failed to inspect root {}: {}",
                        path.display(),
                        error_text(&error, "lstat", path)
                    ),
                );
            }
            return None;
        }
    };
    if initial.file_type().is_symlink() {
        if !allow_symlink {
            return None;
        }
    } else if !is_trusted_directory(&initial) {
        warn_safely(
            warn,
            &format!(
                "spill-local: skipped unsafe root {}: expected a directory owned by the current user and not writable by group or others",
                path.display()
            ),
        );
        return None;
    }
    let canonical = match std::fs::canonicalize(path)
        .and_then(|canonical| std::fs::symlink_metadata(&canonical).map(|stats| (canonical, stats)))
    {
        Ok(found) => found,
        Err(error) => {
            if !is_enoent(&error) {
                warn_safely(
                    warn,
                    &format!(
                        "spill-local: failed to resolve root {}: {}",
                        path.display(),
                        error_text(&error, "realpath", path)
                    ),
                );
            }
            return None;
        }
    };
    let (canonical, stats) = canonical;
    let protected = match has_protected_ancestors(&canonical) {
        Ok(protected) => protected,
        Err(error) => {
            if !is_enoent(&error) {
                warn_safely(
                    warn,
                    &format!(
                        "spill-local: failed to inspect ancestors of root {}: {}",
                        canonical.display(),
                        error_text(&error, "lstat", &canonical)
                    ),
                );
            }
            return None;
        }
    };
    if !is_trusted_directory(&stats) || !protected {
        warn_safely(
            warn,
            &format!(
                "spill-local: skipped unsafe root {}: expected a current-user-owned directory with protected write and ancestor permissions",
                canonical.display()
            ),
        );
        return None;
    }
    let identity = root_identity(&canonical, &stats);
    Some(ResolvedRoot {
        path: canonical,
        identity,
    })
}

/// Directory entry names, in the order the platform lists them (`readdir`).
fn read_names(dir: &Path) -> io::Result<Vec<String>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir)? {
        names.push(entry?.file_name().to_string_lossy().into_owned());
    }
    Ok(names)
}

/// Milliseconds since the epoch of a file's modification time (`mtimeMs`).
fn mtime_ms(stats: &Metadata) -> f64 {
    match stats.modified() {
        Ok(time) => match time.duration_since(std::time::UNIX_EPOCH) {
            Ok(elapsed) => elapsed.as_secs_f64() * 1000.0,
            Err(before) => -(before.duration().as_secs_f64() * 1000.0),
        },
        Err(_) => f64::INFINITY,
    }
}

/// `unlinkIdempotent`: a concurrent disappearance counts as success.
fn unlink_idempotent(path: &Path, warn: WarnFn) {
    if let Err(error) = std::fs::remove_file(path) {
        if is_enoent(&error) {
            return;
        }
        warn_safely(
            warn,
            &format!(
                "spill-local: failed to delete {}: {}",
                path.display(),
                error_text(&error, "unlink", path)
            ),
        );
    }
}

/// `sweepSessionDir`: delete expired regular files; `true` when nothing remains.
fn sweep_session_dir(dir: &Path, cutoff_ms: f64, warn: WarnFn) -> bool {
    let names = match read_names(dir) {
        Ok(names) => names,
        Err(error) => {
            warn_safely(
                warn,
                &format!(
                    "spill-local: failed to read {}: {}",
                    dir.display(),
                    error_text(&error, "scandir", dir)
                ),
            );
            return false;
        }
    };
    let mut remaining = names.len();
    for name in names {
        let path = dir.join(&name);
        let stats = match std::fs::symlink_metadata(&path) {
            Ok(stats) => stats,
            Err(error) => {
                if is_enoent(&error) {
                    remaining -= 1;
                    continue;
                }
                warn_safely(
                    warn,
                    &format!(
                        "spill-local: failed to stat {}: {}",
                        path.display(),
                        error_text(&error, "lstat", &path)
                    ),
                );
                continue;
            }
        };
        if !stats.file_type().is_file() {
            continue;
        }
        if mtime_ms(&stats) >= cutoff_ms {
            continue;
        }
        unlink_idempotent(&path, warn);
        remaining -= 1;
    }
    remaining == 0
}

/// `sweepSpillRoots`: across each trusted root, delete expired regular files
/// under its `session-<12 hex>` directories and prune each emptied one; a
/// root is itself removed only when every candidate naming it is prunable.
pub fn sweep_spill_roots(roots: &[SweepRoot], cutoff_ms: f64, warn: WarnFn) {
    let mut order: Vec<String> = Vec::new();
    let mut by_identity: HashMap<String, SweepRoot> = HashMap::new();
    for candidate in roots {
        let Some(resolved) = resolve_root(&candidate.path, false, warn) else {
            continue;
        };
        let prunable = by_identity
            .get(&resolved.identity)
            .map_or(true, |existing| existing.prune_when_empty)
            && candidate.prune_when_empty;
        if !by_identity.contains_key(&resolved.identity) {
            order.push(resolved.identity.clone());
        }
        by_identity.insert(
            resolved.identity,
            SweepRoot {
                path: resolved.path,
                prune_when_empty: prunable,
            },
        );
    }
    for identity in order {
        let root = &by_identity[&identity];
        let entries = match read_names(&root.path) {
            Ok(entries) => entries,
            Err(error) => {
                if !is_enoent(&error) {
                    warn_safely(
                        warn,
                        &format!(
                            "spill-local: failed to read root {}: {}",
                            root.path.display(),
                            error_text(&error, "scandir", &root.path)
                        ),
                    );
                }
                continue;
            }
        };
        let mut emptiable = true;
        for name in entries {
            if !is_session_dir_name(&name) {
                emptiable = false;
                continue;
            }
            let dir = root.path.join(&name);
            let stats = match std::fs::symlink_metadata(&dir) {
                Ok(stats) => stats,
                Err(error) => {
                    if !is_enoent(&error) {
                        warn_safely(
                            warn,
                            &format!(
                                "spill-local: failed to stat {}: {}",
                                dir.display(),
                                error_text(&error, "lstat", &dir)
                            ),
                        );
                    }
                    continue;
                }
            };
            if !is_trusted_directory(&stats) {
                warn_safely(
                    warn,
                    &format!("spill-local: skipped unsafe session directory {}", dir.display()),
                );
                emptiable = false;
                continue;
            }
            if !sweep_session_dir(&dir, cutoff_ms, warn) {
                emptiable = false;
                continue;
            }
            if let Err(error) = std::fs::remove_dir(&dir) {
                emptiable = false;
                if !is_enoent(&error) && !is_enotempty(&error) {
                    warn_safely(
                        warn,
                        &format!(
                            "spill-local: failed to prune {}: {}",
                            dir.display(),
                            error_text(&error, "rmdir", &dir)
                        ),
                    );
                }
            }
        }
        if root.prune_when_empty && emptiable {
            if let Err(error) = std::fs::remove_dir(&root.path) {
                if !is_enoent(&error) && !is_enotempty(&error) {
                    warn_safely(
                        warn,
                        &format!(
                            "spill-local: failed to prune root {}: {}",
                            root.path.display(),
                            error_text(&error, "rmdir", &root.path)
                        ),
                    );
                }
            }
        }
    }
}

/// Trusted `dsh-spill-<6>` directories directly under `base`.
fn discover_default_root_records(warn: WarnFn, base: &Path) -> Vec<ResolvedRoot> {
    let entries = match read_names(base) {
        Ok(entries) => entries,
        Err(error) => {
            warn_safely(
                warn,
                &format!(
                    "spill-local: failed to scan {} for default roots: {}",
                    base.display(),
                    error_text(&error, "scandir", base)
                ),
            );
            return Vec::new();
        }
    };
    entries
        .into_iter()
        .filter(|name| is_default_root_name(name))
        .filter_map(|name| resolve_root(&base.join(name), false, warn))
        .collect()
}

/// `discoverDefaultRoots`: canonical paths of trusted prior default roots.
pub fn discover_default_roots(warn: WarnFn, base: &Path) -> Vec<PathBuf> {
    discover_default_root_records(warn, base)
        .into_iter()
        .map(|root| root.path)
        .collect()
}

/// `gatherSweepRoots`: discovered default roots (prunable) and the active
/// root (never prunable; its identity overrides a matching discovery).
pub fn gather_sweep_roots(active_root: &Path, warn: WarnFn, defaults_base: &Path) -> Vec<SweepRoot> {
    let discovered = discover_default_root_records(warn, defaults_base);
    let active = resolve_root(active_root, true, warn);
    let mut order: Vec<String> = Vec::new();
    let mut roots: HashMap<String, SweepRoot> = HashMap::new();
    let mut set = |identity: String, root: SweepRoot| {
        if !roots.contains_key(&identity) {
            order.push(identity.clone());
        }
        roots.insert(identity, root);
    };
    for root in discovered {
        set(
            root.identity,
            SweepRoot {
                path: root.path,
                prune_when_empty: true,
            },
        );
    }
    if let Some(active) = active {
        set(
            active.identity,
            SweepRoot {
                path: active.path,
                prune_when_empty: false,
            },
        );
    }
    order
        .into_iter()
        .filter_map(|identity| roots.remove(&identity))
        .collect()
}
