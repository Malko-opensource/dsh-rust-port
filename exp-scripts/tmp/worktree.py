import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/worktree/spec.rs'; s=open(p).read()
a=s.index("/// `ctx.fs.resolve(path, { cwd })` for identity checks")
b=s.index("/// `plugin:worktree/created` and `plugin:worktree/entered`.")
new='''fn fs_error(message: String, code: &'static str) -> WorktreeError {
    WorktreeError { message, code }
}

/// `fsErrorFromErrno(operation, displayPath, error)` (fs/errno.ts) for a Rust I/O error. The `FS_IO_ERROR` text
/// is Rust's description of the error, not Node's.
fn errno_error(operation: &str, display: &str, error: &std::io::Error) -> WorktreeError {
    use std::io::ErrorKind;
    let failure = format!("cannot {operation} \\"{display}\\"");
    match error.kind() {
        ErrorKind::NotFound | ErrorKind::NotADirectory => {
            fs_error(format!("{failure}: not found"), "FS_NOT_FOUND")
        }
        ErrorKind::PermissionDenied => fs_error(
            format!("{failure}: permission denied"),
            "FS_PERMISSION_DENIED",
        ),
        ErrorKind::IsADirectory => fs_error(
            format!("{failure}: not a regular file"),
            "FS_NOT_REGULAR_FILE",
        ),
        _ => fs_error(format!("{failure}: {error}"), "FS_IO_ERROR"),
    }
}

/// Node's `path.resolve(cwd, path)`: absolute, `.` and `..` collapsed lexically.
fn lexical_resolve(cwd: &std::path::Path, path: &str) -> std::path::PathBuf {
    use std::path::{Component, PathBuf};
    let base = if cwd.is_absolute() {
        cwd.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(cwd)
    };
    let mut out = PathBuf::new();
    for component in base.join(path).components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out
}

/// `expandHomePrefix(path)`.
fn expand_home(path: &str) -> String {
    let windows_tilde = cfg!(windows) && path.starts_with("~\\\\");
    if path == "~" || path.starts_with("~/") || windows_tilde {
        let home = std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default();
        return format!("{home}{}", &path[1..]);
    }
    path.to_string()
}

/// `localDisplayPath(cwd, path)`: on POSIX a spelling with a `..` segment stays as written, so links resolve before
/// their parent is taken; otherwise (and on Windows) `path.resolve`.
fn display_path(cwd: &std::path::Path, path: &str) -> String {
    if cfg!(windows) {
        return lexical_resolve(cwd, path).to_string_lossy().into_owned();
    }
    let absolute_cwd = if cwd.is_absolute() {
        cwd.to_string_lossy().into_owned()
    } else {
        format!(
            "{}/{}",
            std::env::current_dir().unwrap_or_default().display(),
            cwd.display()
        )
    };
    let raw = if path.starts_with('/') {
        path.to_string()
    } else {
        format!("{absolute_cwd}/{path}")
    };
    if raw.split('/').any(|segment| segment == "..") {
        raw
    } else {
        lexical_resolve(cwd, path).to_string_lossy().into_owned()
    }
}

/// Node's POSIX `path.dirname`.
fn posix_dirname(path: &str) -> String {
    let bytes = path.as_bytes();
    if bytes.is_empty() {
        return ".".into();
    }
    let has_root = bytes[0] == b'/';
    let mut end: Option<usize> = None;
    let mut matched_slash = true;
    for i in (1..bytes.len()).rev() {
        if bytes[i] == b'/' {
            if !matched_slash {
                end = Some(i);
                break;
            }
        } else {
            matched_slash = false;
        }
    }
    match end {
        None => if has_root { "/" } else { "." }.into(),
        Some(1) if has_root => "//".into(),
        Some(e) => path[..e].to_string(),
    }
}

/// Node's POSIX `path.basename` (no extension argument).
fn posix_basename(path: &str) -> String {
    let trimmed = path.trim_end_matches('/');
    match trimmed.rfind('/') {
        Some(i) => trimmed[i + 1..].to_string(),
        None => trimmed.to_string(),
    }
}

/// A canonical path without Windows' verbatim prefix where an ordinary spelling names the same file, as the
/// `dunce` crate does: `\\\\?\\C:\\x` becomes `C:\\x` and `\\\\?\\UNC\\server\\share` becomes `\\\\server\\share`.
pub fn simplified(path: std::path::PathBuf) -> std::path::PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\\\?\\UNC\\") {
        if !rest.contains('/') && text.len() < 260 {
            return std::path::PathBuf::from(format!(r"\\\\{rest}"));
        }
        return path;
    }
    if let Some(rest) = text.strip_prefix(r"\\\\?\\") {
        let drive = rest.as_bytes();
        let plain = drive.len() >= 2
            && drive[0].is_ascii_alphabetic()
            && drive[1] == b':'
            && (drive.len() == 2 || drive[2] == b'\\\\')
            && !rest.contains('/')
            && text.len() < 260
            && !rest
                .split('\\\\')
                .skip(1)
                .any(|c| c == "." || c == ".." || c.ends_with('.') || c.ends_with(' '));
        if plain {
            return std::path::PathBuf::from(rest);
        }
    }
    path
}

fn realpath(path: &str) -> std::io::Result<std::path::PathBuf> {
    std::fs::canonicalize(path).map(simplified)
}

fn parent_of(path: &str) -> String {
    if cfg!(windows) {
        std::path::Path::new(path)
            .parent()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.to_string())
    } else {
        posix_dirname(path)
    }
}

fn name_of(path: &str) -> String {
    if cfg!(windows) {
        std::path::Path::new(path)
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    } else {
        posix_basename(path)
    }
}

/// `ctx.fs.resolve(path, { cwd }).targetKey` on the local provider (`resolveLocalTarget`, fs-local fsio.ts): the
/// realpath of the display path, or for a missing target the realpath of its nearest existing ancestor with the
/// missing names appended. Only absence (`ENOENT`) continues the walk: a file as a parent, a missing directory
/// crossed by `..`, a permission or I/O failure stop it with the provider's `FS_*` error.
pub fn resolve_path(cwd: &std::path::Path, path: &str) -> Result<std::path::PathBuf, WorktreeError> {
    use std::io::ErrorKind;
    if path.trim().is_empty() {
        return Err(fs_error(
            "file_path must be a non-empty string".into(),
            "FS_NOT_FOUND",
        ));
    }
    let display = display_path(cwd, &expand_home(path));
    match realpath(&display) {
        Ok(target) => return Ok(target),
        Err(error) if error.kind() == ErrorKind::NotADirectory => {
            return Err(fs_error(
                format!("cannot resolve \\"{display}\\": a parent path segment is not a directory"),
                "FS_NOT_FOUND",
            ))
        }
        Err(error) if error.kind() != ErrorKind::NotFound => {
            return Err(errno_error("resolve", &display, &error))
        }
        Err(_) => {}
    }
    let mut missing = vec![name_of(&display)];
    let mut ancestor = parent_of(&display);
    loop {
        match realpath(&ancestor) {
            Ok(real) => {
                if missing.iter().any(|m| m == "..") {
                    return Err(fs_error(
                        format!("cannot resolve \\"{display}\\": parent traversal crosses a missing directory"),
                        "FS_NOT_FOUND",
                    ));
                }
                if cfg!(windows) && !real.is_dir() {
                    return Err(fs_error(
                        format!("cannot resolve \\"{display}\\": a parent path segment is not a directory"),
                        "FS_NOT_FOUND",
                    ));
                }
                let mut out = real;
                for name in missing.iter().filter(|m| !m.is_empty() && *m != ".") {
                    out.push(name);
                }
                return Ok(out);
            }
            Err(error) if error.kind() != ErrorKind::NotFound => {
                return Err(errno_error("resolve", &display, &error))
            }
            Err(_) => {
                let parent = parent_of(&ancestor);
                if parent == ancestor {
                    return Ok(std::path::PathBuf::from(display));
                }
                missing.insert(0, name_of(&ancestor));
                ancestor = parent;
            }
        }
    }
}

/// The canonical locations `checkoutIdentity` confirmed. Only [`checkout_identity`] makes one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckoutIdentity {
    root: std::path::PathBuf,
    target: std::path::PathBuf,
}

impl CheckoutIdentity {
    pub fn root(&self) -> &std::path::Path {
        &self.root
    }

    pub fn target(&self) -> &std::path::Path {
        &self.target
    }
}

/// `checkoutIdentity` (removal.ts): `path` must be the canonical name of a directory strictly inside the configured
/// pool, the pool inside the canonical `repository_root`, and `repository_root` still the repository's top level.
/// `show_toplevel` runs `git rev-parse --show-toplevel` in `repository_root` (with the owner's policy) and returns
/// its stdout. `Ok(None)` when a check fails; a filesystem failure while resolving is an error.
pub fn checkout_identity(
    directory: &str,
    path: &str,
    repository_root: &str,
    show_toplevel: &mut dyn FnMut(&str) -> Result<String, WorktreeError>,
) -> Result<Option<CheckoutIdentity>, WorktreeError> {
    let base = std::path::Path::new(repository_root);
    let root = resolve_path(base, repository_root)?;
    let pool = resolve_path(base, directory)?;
    let target = resolve_path(base, path)?;
    let contains = |outer: &std::path::Path, inner: &std::path::Path| inner.starts_with(outer);
    if root.to_string_lossy() != repository_root
        || target.to_string_lossy() != path
        || !contains(&root, &pool)
        || !contains(&pool, &target)
        || pool == target
    {
        return Ok(None);
    }
    let top = show_toplevel(repository_root)?;
    let top = top
        .strip_suffix('\\n')
        .map(|t| t.strip_suffix('\\r').unwrap_or(t))
        .unwrap_or(&top);
    if resolve_path(base, top)? != root {
        return Ok(None);
    }
    Ok(Some(CheckoutIdentity { root, target }))
}

/// A restoration whose checks passed. Only [`restore_preflight`] makes one, and the restoring Git commands are
/// built from it, so no restore command exists without a successful preflight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestorePlan {
    identity: CheckoutIdentity,
    path: String,
    branch: String,
    base_commit: String,
    repository_root: String,
}

impl RestorePlan {
    pub fn identity(&self) -> &CheckoutIdentity {
        &self.identity
    }

    /// The checks the original runs next (`assertBranchName` and the commit lookup), in order.
    pub fn verify_commands(&self) -> Vec<GitCommand> {
        let head = format!("refs/heads/{}", self.branch);
        let commit = format!("{}^{{commit}}", self.base_commit);
        vec![
            GitCommand::new(&self.repository_root, &["check-ref-format", &head]),
            GitCommand::new(
                &self.repository_root,
                &["rev-parse", "--verify", "--end-of-options", &commit],
            ),
        ]
    }

    /// The `worktree add`: a recreated branch starts at the base commit, an existing one is checked out as is;
    /// followed by [`filter_query`] on the path and [`RestorePlan::reset_command`].
    pub fn add_command(&self, branch_recreated: bool) -> GitCommand {
        let mut args = vec![
            "--work-tree",
            self.repository_root.as_str(),
            "worktree",
            "add",
            "--no-checkout",
        ];
        if branch_recreated {
            args.extend(["-b", &self.branch, "--", &self.path, &self.base_commit]);
        } else {
            args.extend(["--", &self.path, &self.branch]);
        }
        GitCommand::new(&self.repository_root, &args)
    }

    /// The populating `reset --hard HEAD` of the restored checkout with its filter overrides.
    pub fn reset_command(&self, filter_query_stdout: &str) -> GitCommand {
        reset_command(&self.path, "HEAD", filter_query_stdout)
    }
}

/// `restoreCheckout`'s checks before any Git change, in the original order: the path must not exist, the branch must
/// be a relative name not starting with `-`, the base commit a full object name, and the identity confirmed. `cwd`
/// is the session directory a relative `path` is probed against (`ctx.fs.lstat`).
pub fn restore_preflight(
    cwd: &std::path::Path,
    directory: &str,
    path: &str,
    branch: &str,
    base_commit: &str,
    repository_root: &str,
    show_toplevel: &mut dyn FnMut(&str) -> Result<String, WorktreeError>,
) -> Result<RestorePlan, WorktreeError> {
    use std::io::ErrorKind;
    if path.trim().is_empty() {
        return Err(fs_error(
            "file_path must be a non-empty string".into(),
            "FS_NOT_FOUND",
        ));
    }
    let probe = display_path(cwd, &expand_home(path));
    match std::fs::symlink_metadata(&probe) {
        Ok(_) => {
            return Err(WorktreeError {
                message: format!("worktree path already exists: {path}"),
                code: "WORKTREE_ALREADY_EXISTS",
            })
        }
        Err(error)
            if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
        Err(error) => return Err(errno_error("stat", &probe, &error)),
    }
    if !relative_path(branch) || branch.starts_with('-') {
        return Err(invalid(
            "worktree branch must be a relative Git branch name",
        ));
    }
    if !is_full_commit(base_commit) {
        return Err(invalid(
            "worktree baseCommit must be a full commit object name",
        ));
    }
    let identity = checkout_identity(directory, path, repository_root, show_toplevel)?.ok_or_else(|| {
        invalid("worktree restoration must use a canonical directory inside the configured pool of the source checkout root")
    })?;
    Ok(RestorePlan {
        identity,
        path: path.to_string(),
        branch: branch.to_string(),
        base_commit: base_commit.to_string(),
        repository_root: repository_root.to_string(),
    })
}

'''
s=s[:a]+new+s[b:]
# remove free restore_add_command
a=s.index("/// The `worktree add` of a restoration:")
b=s.index("/// The branch of a `git worktree list --porcelain` record")
s=s[:a]+s[b:]
open(p,'w').write(s)
