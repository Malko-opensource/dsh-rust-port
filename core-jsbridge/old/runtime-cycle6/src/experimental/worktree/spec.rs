//! Pure parts of `packages/experimental/worktree/src/{index,name,error,archive,projection}.ts`.

use regex::Regex;
use serde_json::Value;
use std::sync::OnceLock;

/// `WORKTREE_ERROR_CODES`.
pub const WORKTREE_ERROR_CODES: [&str; 9] = [
    "WORKTREE_INVALID_ARGUMENT",
    "WORKTREE_ALREADY_EXISTS",
    "WORKTREE_LOCKED",
    "WORKTREE_NOT_FOUND",
    "WORKTREE_NOT_ENTERED",
    "WORKTREE_COMMAND_FAILED",
    "WORKTREE_OUTPUT_TOO_LARGE",
    "WORKTREE_TIMEOUT",
    "WORKTREE_UNAVAILABLE",
];

/// `WorktreeError`: a message and one of [`WORKTREE_ERROR_CODES`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorktreeError {
    pub message: String,
    pub code: &'static str,
}

fn invalid(message: impl Into<String>) -> WorktreeError {
    WorktreeError {
        message: message.into(),
        code: "WORKTREE_INVALID_ARGUMENT",
    }
}

/// `WorktreeService.Config` defaults.
#[derive(Clone, Debug, PartialEq)]
pub struct WorktreeConfig {
    pub retain_on_archive: bool,
    pub directory: String,
    pub name_prefix: String,
    pub git_command: String,
    pub node_command: String,
    pub timeout_ms: f64,
    pub grace_ms: f64,
    pub max_output_bytes: f64,
}

impl Default for WorktreeConfig {
    fn default() -> Self {
        Self {
            retain_on_archive: false,
            directory: ".agents/worktrees".into(),
            name_prefix: "dsh-".into(),
            git_command: "git".into(),
            node_command: "node".into(),
            timeout_ms: 300_000.0,
            grace_ms: 3_000.0,
            max_output_bytes: 65_536.0,
        }
    }
}

/// `relativePath`: non-empty, no `\` or `:`, and no empty, `.`, or `..` segment.
pub fn relative_path(value: &str) -> bool {
    !value.is_empty()
        && !value.contains('\\')
        && !value.contains(':')
        && value
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// `generatedWorktreeName`: the first 8 hex digits of a UUID in the Session id and 2 random
/// bytes, or 4 random bytes. `random` supplies `randomBytes(n)`.
pub fn generated_worktree_name(
    prefix: &str,
    session_id: &str,
    random: impl FnOnce(usize) -> Vec<u8>,
) -> String {
    static UUID: OnceLock<Regex> = OnceLock::new();
    let uuid = UUID.get_or_init(|| {
        Regex::new(r"(?i-u:[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12})")
            .expect("static")
    });
    let hex = |bytes: Vec<u8>| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    match uuid.find(session_id) {
        None => format!("{prefix}{}", hex(random(4))),
        Some(m) => format!(
            "{prefix}{}-{}",
            m.as_str()[..8].to_ascii_lowercase(),
            hex(random(2))
        ),
    }
}

/// A checked creation request (`WorktreeSpec`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorktreeSpec {
    pub branch: String,
    pub revision: String,
    pub fetch: bool,
}

/// `resolve(agent, request)`: the checks before any command runs.
pub fn resolve(
    name: Option<&str>,
    from: Option<&str>,
    fetch: Option<bool>,
    generated: impl FnOnce() -> String,
) -> Result<WorktreeSpec, WorktreeError> {
    let branch = name.map_or_else(generated, str::to_string);
    if !relative_path(&branch) || branch.starts_with('-') {
        return Err(invalid("worktree name must be a relative Git branch name"));
    }
    let revision = from.unwrap_or("HEAD").to_string();
    if revision.is_empty() {
        return Err(invalid(
            "worktree from must name a local commit, branch, or tag",
        ));
    }
    let fetch = fetch == Some(true);
    if fetch && !revision.starts_with("refs/remotes/") {
        return Err(invalid(
            "worktree fetch needs from to name a remote-tracking branch under refs/remotes/",
        ));
    }
    Ok(WorktreeSpec {
        branch,
        revision,
        fetch,
    })
}

/// `gitArgv`: Git with hooks and fsmonitor off.
pub fn git_argv(git_command: &str, args: &[&str]) -> Vec<String> {
    let mut argv = vec![
        git_command.to_string(),
        "-c".into(),
        "core.hooksPath=/dev/null".into(),
        "-c".into(),
        "core.fsmonitor=false".into(),
    ];
    argv.extend(args.iter().map(|a| a.to_string()));
    argv
}

/// `fetchRemoteBranch`: from `git remote` output, the longest configured remote that owns
/// `reference` and the fetch arguments; `Err` when none does or the branch is not relative.
pub fn remote_fetch(remote_output: &str, reference: &str) -> Result<Vec<String>, WorktreeError> {
    let rest = &reference["refs/remotes/".len().min(reference.len())..];
    let mut owners: Vec<&str> = remote_output
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .filter(|name| !name.is_empty() && rest.starts_with(&format!("{name}/")))
        .collect();
    owners.sort_by(|a, b| b.encode_utf16().count().cmp(&a.encode_utf16().count()));
    let remote = owners.first().copied();
    let branch = remote.map_or("", |r| &rest[r.len() + 1..]);
    match remote {
        Some(remote) if relative_path(branch) => Ok([
            "fetch",
            "--quiet",
            "--no-tags",
            "--no-recurse-submodules",
            "--no-write-fetch-head",
            "--no-auto-maintenance",
            "--end-of-options",
            remote,
        ]
        .iter()
        .map(|s| s.to_string())
        .chain([format!("+refs/heads/{branch}:{reference}")])
        .collect()),
        _ => Err(invalid(format!(
            "worktree from is not a remote-tracking branch of a configured remote: {reference}"
        ))),
    }
}

/// Inherited variables every worktree Git command clears (`GIT_ENV` of `src/process.ts`): repository,
/// attribute-tree, command-line configuration and replacement-ref selectors.
pub const GIT_ENV_CLEARED: [&str; 15] = [
    "GIT_DIR",
    "GIT_WORK_TREE",
    "GIT_COMMON_DIR",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_ALTERNATE_OBJECT_DIRECTORIES",
    "GIT_CONFIG",
    "GIT_CONFIG_PARAMETERS",
    "GIT_CONFIG_COUNT",
    "GIT_CEILING_DIRECTORIES",
    "GIT_PREFIX",
    "GIT_SHALLOW_FILE",
    "GIT_GRAFT_FILE",
    "GIT_REPLACE_REF_BASE",
    "GIT_ATTR_SOURCE",
];

/// One Git invocation of the service: working directory, arguments after the `git` command, the exit codes it
/// accepts and the variables it sets on top of the cleared [`GIT_ENV_CLEARED`] set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GitCommand {
    pub cwd: String,
    pub args: Vec<String>,
    pub allowed_exit_codes: Vec<i32>,
    pub env: Vec<(String, String)>,
}

impl GitCommand {
    fn new(cwd: &str, args: &[&str]) -> Self {
        Self {
            cwd: cwd.to_string(),
            args: args.iter().map(|a| a.to_string()).collect(),
            allowed_exit_codes: vec![0],
            env: Vec::new(),
        }
    }

    /// The process environment of the command: `base` without [`GIT_ENV_CLEARED`], then [`Self::env`].
    pub fn environment(
        &self,
        base: impl IntoIterator<Item = (String, String)>,
    ) -> Vec<(String, String)> {
        let mut env: Vec<(String, String)> = base
            .into_iter()
            .filter(|(k, _)| !GIT_ENV_CLEARED.contains(&k.as_str()))
            .collect();
        for (key, value) in &self.env {
            env.retain(|(k, _)| k != key);
            env.push((key.clone(), value.clone()));
        }
        env
    }
}

/// `filterOverrides`' query of the checkout's configured filter keys (exit 1: none configured).
pub fn filter_query(path: &str) -> GitCommand {
    GitCommand {
        allowed_exit_codes: vec![0, 1],
        ..GitCommand::new(
            path,
            &[
                "config",
                "--null",
                "--name-only",
                "--get-regexp",
                "^filter\\.",
            ],
        )
    }
}

/// `filterOverrides`: `GIT_CONFIG_*` variables that empty the clean, smudge and process commands and clear
/// `required` of every configured filter driver, for one command, without changing Git config. Drivers keep the
/// order of their first key in `stdout` (NUL-separated names from [`filter_query`]).
pub fn filter_overrides(stdout: &str) -> Vec<(String, String)> {
    const ATTRIBUTES: [&str; 4] = ["clean", "smudge", "process", "required"];
    let mut drivers: Vec<&str> = Vec::new();
    for key in stdout.split('\0') {
        let Some(separator) = key.rfind('.') else {
            continue;
        };
        if separator > "filter.".len()
            && key.starts_with("filter.")
            && ATTRIBUTES.contains(&&key[separator + 1..])
        {
            let driver = &key["filter.".len()..separator];
            if !drivers.contains(&driver) {
                drivers.push(driver);
            }
        }
    }
    let mut overrides = vec![(
        "GIT_CONFIG_COUNT".to_string(),
        (drivers.len() * 4).to_string(),
    )];
    let mut index = 0;
    for driver in drivers {
        for attribute in ATTRIBUTES {
            overrides.push((
                format!("GIT_CONFIG_KEY_{index}"),
                format!("filter.{driver}.{attribute}"),
            ));
            overrides.push((
                format!("GIT_CONFIG_VALUE_{index}"),
                if attribute == "required" { "false" } else { "" }.to_string(),
            ));
            index += 1;
        }
    }
    overrides
}

/// The populating reset of a new or restored checkout, carrying the filter overrides of its checkout
/// (`revision` is the base commit on creation and `HEAD` on restoration). Private: creation uses
/// [`create_reset_command`], restoration [`restore_checkout`].
fn reset_command(path: &str, revision: &str, filter_query_stdout: &str) -> GitCommand {
    GitCommand {
        env: filter_overrides(filter_query_stdout),
        ..GitCommand::new(
            path,
            &[
                "--work-tree",
                path,
                "reset",
                "--hard",
                "--no-recurse-submodules",
                revision,
            ],
        )
    }
}

/// The populating `reset --hard <base commit>` of a created checkout, with the filter overrides from the
/// [`filter_query`] output that [`create_commands`] ends with.
pub fn create_reset_command(
    path: &str,
    base_commit: &str,
    filter_query_stdout: &str,
) -> GitCommand {
    reset_command(path, base_commit, filter_query_stdout)
}

/// The Git commands of a creation after the checks, in order (`createCheckout`), up to the filter query; the
/// caller then runs [`create_reset_command`] with the query's output, so the reset never runs a configured filter.
pub fn create_commands(
    repository_root: &str,
    branch: &str,
    path: &str,
    base_commit: &str,
) -> Vec<GitCommand> {
    let head = format!("refs/heads/{branch}");
    vec![
        GitCommand::new(repository_root, &["check-ref-format", &head]),
        GitCommand::new(repository_root, &["rev-parse", "--show-toplevel"]),
        GitCommand {
            allowed_exit_codes: vec![0, 1],
            ..GitCommand::new(repository_root, &["show-ref", "--verify", "--quiet", &head])
        },
        GitCommand::new(
            repository_root,
            &[
                "--work-tree",
                repository_root,
                "worktree",
                "add",
                "--no-checkout",
                "-b",
                branch,
                "--",
                path,
                base_commit,
            ],
        ),
        filter_query(path),
    ]
}

/// The branch of a `git worktree list --porcelain` record (`branch refs/heads/<name>`).
pub fn branch_of(fields: &[String]) -> Option<String> {
    fields
        .iter()
        .find_map(|f| f.strip_prefix("branch refs/heads/"))
        .map(str::to_string)
}

/// Whether a worktree record is locked.
pub fn is_locked(fields: &[String]) -> bool {
    fields
        .iter()
        .any(|f| f == "locked" || f.starts_with("locked "))
}

/// Whether a value is a full 40- or 64-digit commit name (`restoreCheckout`'s check).
pub fn is_full_commit(value: &str) -> bool {
    (value.len() == 40 || value.len() == 64) && value.bytes().all(|b| b.is_ascii_hexdigit())
}

/// `within(root, path)` with the platform separator.
pub fn within(root: &str, path: &str, separator: char) -> bool {
    path == root || path.starts_with(&format!("{root}{separator}"))
}

/// `PREPARE_DIRECTORY`, the Node script that makes the pool and the checkout directory.
pub const PREPARE_DIRECTORY: &str = "\nimport fs from 'node:fs/promises';\nimport path from 'node:path';\nasync function main() {\n  const [root, destination] = process.argv.slice(1);\n  await fs.mkdir(path.dirname(root), { recursive: true });\n  let created = false;\n  try {\n    await fs.mkdir(root);\n    created = true;\n  } catch (error) {\n    if (error.code !== 'EEXIST' || !(await fs.stat(root)).isDirectory()) throw error;\n  }\n  if (created) await fs.writeFile(path.join(root, '.gitignore'), '*\\n', { flag: 'wx' });\n  await fs.mkdir(path.dirname(destination), { recursive: true });\n  await fs.mkdir(destination);\n}\nmain().catch(error => { console.error(error.message); process.exitCode = 1; });\n";

fn fs_error(message: String, code: &'static str) -> WorktreeError {
    WorktreeError { message, code }
}

/// `fsErrorFromErrno(operation, displayPath, error)` (fs/errno.ts) for a Rust I/O error. The `FS_IO_ERROR` text
/// is Rust's description of the error, not Node's.
fn errno_error(operation: &str, display: &str, error: &std::io::Error) -> WorktreeError {
    use std::io::ErrorKind;
    let failure = format!("cannot {operation} \"{display}\"");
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

/// Node's `path.resolve(cwd, path)`: absolute, `.` and `..` collapsed lexically. On Windows this is
/// [`win32_resolve`] (a drive-relative `C:pool` resolves against the cwd of its drive).
fn lexical_resolve(cwd: &std::path::Path, path: &str) -> std::path::PathBuf {
    use std::path::{Component, PathBuf};
    if cfg!(windows) {
        let process_cwd = std::env::current_dir().unwrap_or_default();
        let resolved = win32_resolve(
            &[&cwd.to_string_lossy(), path],
            &|device| std::env::var(format!("={device}")).ok(),
            &process_cwd.to_string_lossy(),
        );
        return PathBuf::from(resolved);
    }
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

fn win32_separator(unit: u8) -> bool {
    unit == b'\\' || unit == b'/'
}

/// Node's internal `normalizeString(path, allowAboveRoot, '\\', isPathSeparator)`.
fn win32_normalize(path: &str, allow_above_root: bool) -> String {
    let bytes = path.as_bytes();
    let mut res = String::new();
    let mut last_segment_length: usize = 0;
    let mut last_slash: isize = -1;
    let mut dots: i32 = 0;
    let mut code: u8 = 0;
    let mut i: usize = 0;
    while i <= bytes.len() {
        if i < bytes.len() {
            code = bytes[i];
        } else if win32_separator(code) {
            break;
        } else {
            code = b'/';
        }
        if win32_separator(code) {
            if last_slash == i as isize - 1 || dots == 1 {
                // A repeated separator or a `.` segment adds nothing.
            } else if dots == 2 {
                let ends_in_dots =
                    res.len() >= 2 && last_segment_length == 2 && res.ends_with("..");
                if !ends_in_dots {
                    if res.len() > 2 {
                        match res.rfind('\\') {
                            None => {
                                res.clear();
                                last_segment_length = 0;
                            }
                            Some(index) => {
                                res.truncate(index);
                                last_segment_length = match res.rfind('\\') {
                                    Some(p) => res.len() - 1 - p,
                                    None => res.len(),
                                };
                            }
                        }
                        last_slash = i as isize;
                        dots = 0;
                        i += 1;
                        continue;
                    } else if !res.is_empty() {
                        res.clear();
                        last_segment_length = 0;
                        last_slash = i as isize;
                        dots = 0;
                        i += 1;
                        continue;
                    }
                }
                if allow_above_root {
                    res.push_str(if res.is_empty() { ".." } else { "\\.." });
                    last_segment_length = 2;
                }
            } else {
                let segment = &path[(last_slash + 1) as usize..i];
                if !res.is_empty() {
                    res.push('\\');
                }
                res.push_str(segment);
                last_segment_length = (i as isize - last_slash - 1) as usize;
            }
            last_slash = i as isize;
            dots = 0;
        } else if code == b'.' && dots != -1 {
            dots += 1;
        } else {
            dots = -1;
        }
        i += 1;
    }
    res
}

/// Node's `path.win32.resolve(...args)` (Node 24.22.3 `lib/path.js`). `drive_cwd(device)` is
/// `process.env['=' + device]`, the per-drive cwd Windows keeps; `process_cwd` is `process.cwd()`.
pub fn win32_resolve(
    args: &[&str],
    drive_cwd: &dyn Fn(&str) -> Option<String>,
    process_cwd: &str,
) -> String {
    let mut resolved_device = String::new();
    let mut resolved_tail = String::new();
    let mut resolved_absolute = false;
    let mut i = args.len() as isize - 1;
    while i >= -1 {
        let path: String = if i >= 0 {
            let path = args[i as usize];
            if path.is_empty() {
                i -= 1;
                continue;
            }
            path.to_string()
        } else if resolved_device.is_empty() {
            let path = process_cwd.to_string();
            let only_cwd =
                args.is_empty() || (args.len() == 1 && (args[0].is_empty() || args[0] == "."));
            if only_cwd && path.bytes().next().is_some_and(win32_separator) {
                return path.replace('/', "\\");
            }
            path
        } else {
            let path = drive_cwd(&resolved_device)
                .filter(|p| !p.is_empty())
                .unwrap_or_else(|| process_cwd.to_string());
            let head: String = path.chars().take(2).collect();
            if head.to_lowercase() != resolved_device.to_lowercase()
                && path.as_bytes().get(2) == Some(&b'\\')
            {
                format!("{resolved_device}\\")
            } else {
                path
            }
        };
        let bytes = path.as_bytes();
        let len = bytes.len();
        let mut root_end = 0;
        let mut device = String::new();
        let mut is_absolute = false;
        let code = bytes[0];
        if len == 1 {
            if win32_separator(code) {
                root_end = 1;
                is_absolute = true;
            }
        } else if win32_separator(code) {
            is_absolute = true;
            if win32_separator(bytes[1]) {
                let mut j = 2;
                let mut last = j;
                while j < len && !win32_separator(bytes[j]) {
                    j += 1;
                }
                if j < len && j != last {
                    let first_part = &path[last..j];
                    last = j;
                    while j < len && win32_separator(bytes[j]) {
                        j += 1;
                    }
                    if j < len && j != last {
                        last = j;
                        while j < len && !win32_separator(bytes[j]) {
                            j += 1;
                        }
                        if j == len || j != last {
                            if first_part != "." && first_part != "?" {
                                device = format!("\\\\{first_part}\\{}", &path[last..j]);
                                root_end = j;
                            } else {
                                device = format!("\\\\{first_part}");
                                root_end = 4;
                            }
                        }
                    }
                }
            } else {
                root_end = 1;
            }
        } else if code.is_ascii_alphabetic() && bytes[1] == b':' {
            device = path[..2].to_string();
            root_end = 2;
            if len > 2 && win32_separator(bytes[2]) {
                is_absolute = true;
                root_end = 3;
            }
        }
        if !device.is_empty() {
            if !resolved_device.is_empty() {
                if device.to_lowercase() != resolved_device.to_lowercase() {
                    i -= 1;
                    continue;
                }
            } else {
                resolved_device = device;
            }
        }
        if resolved_absolute {
            if !resolved_device.is_empty() {
                break;
            }
        } else {
            resolved_tail = format!("{}\\{resolved_tail}", &path[root_end..]);
            resolved_absolute = is_absolute;
            if is_absolute && !resolved_device.is_empty() {
                break;
            }
        }
        i -= 1;
    }
    let tail = win32_normalize(&resolved_tail, !resolved_absolute);
    if resolved_absolute {
        format!("{resolved_device}\\{tail}")
    } else {
        let joined = format!("{resolved_device}{tail}");
        if joined.is_empty() {
            ".".into()
        } else {
            joined
        }
    }
}

/// `expandHomePrefix(path)`.
fn expand_home(path: &str) -> String {
    let windows_tilde = cfg!(windows) && path.starts_with("~\\");
    if path == "~" || path.starts_with("~/") || windows_tilde {
        let home =
            std::env::var(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).unwrap_or_default();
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

/// libuv's `uv_fs_realpath` on Windows (`fs__realpath_handle`), whose result `fs.realpath` reports: the
/// `GetFinalPathNameByHandleW` name loses its `\\?\` prefix, `\\?\UNC\server\share` becomes `\\server\share`, with
/// no length limit (Rust's `canonicalize` keeps the prefix). Any other spelling is returned unchanged.
pub fn simplified(path: std::path::PathBuf) -> std::path::PathBuf {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::{OsStrExt, OsStringExt};
        let units: Vec<u16> = path.as_os_str().encode_wide().collect();
        match strip_verbatim(&units) {
            Some(stripped) => std::path::PathBuf::from(std::ffi::OsString::from_wide(&stripped)),
            None => path,
        }
    }
    #[cfg(not(windows))]
    {
        let units: Vec<u16> = path.to_string_lossy().encode_utf16().collect();
        match strip_verbatim(&units) {
            Some(stripped) => std::path::PathBuf::from(String::from_utf16_lossy(&stripped)),
            None => path,
        }
    }
}

fn strip_verbatim(units: &[u16]) -> Option<Vec<u16>> {
    let unc: Vec<u16> = r"\\?\UNC\".encode_utf16().collect();
    let long: Vec<u16> = r"\\?\".encode_utf16().collect();
    if units.starts_with(&unc) {
        // `w_realpath_ptr += 6; *w_realpath_ptr = L'\\'`: `\\?\UNC\x` -> `\\x`.
        let mut out = vec![u16::from(b'\\')];
        out.extend_from_slice(&units[7..]);
        return Some(out);
    }
    if units.starts_with(&long) {
        return Some(units[4..].to_vec());
    }
    None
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
pub fn resolve_path(
    cwd: &std::path::Path,
    path: &str,
) -> Result<std::path::PathBuf, WorktreeError> {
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
                format!("cannot resolve \"{display}\": a parent path segment is not a directory"),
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
                        format!("cannot resolve \"{display}\": parent traversal crosses a missing directory"),
                        "FS_NOT_FOUND",
                    ));
                }
                if cfg!(windows) && !real.is_dir() {
                    return Err(fs_error(
                        format!("cannot resolve \"{display}\": a parent path segment is not a directory"),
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
        .strip_suffix('\n')
        .map(|t| t.strip_suffix('\r').unwrap_or(t))
        .unwrap_or(&top);
    if resolve_path(base, top)? != root {
        return Ok(None);
    }
    Ok(Some(CheckoutIdentity { root, target }))
}

/// A restoration whose checks passed. Only [`restore_preflight`] makes one, and only [`restore_checkout`] builds
/// the restoring Git commands from it.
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

    /// The checks the original runs next, in order: `assertBranchName` (exit 1 means "worktree branch must be a
    /// valid Git branch name") and the commit lookup.
    pub(super) fn verify_commands(&self) -> Vec<GitCommand> {
        let head = format!("refs/heads/{}", self.branch);
        let commit = format!("{}^{{commit}}", self.base_commit);
        vec![
            GitCommand {
                allowed_exit_codes: vec![0, 1],
                ..GitCommand::new(&self.repository_root, &["check-ref-format", &head])
            },
            GitCommand::new(
                &self.repository_root,
                &["rev-parse", "--verify", "--end-of-options", &commit],
            ),
        ]
    }

    /// The `worktree add`: a recreated branch starts at the base commit, an existing one is checked out as is;
    /// followed by [`filter_query`] on the path and [`RestorePlan::reset_command`].
    pub(super) fn add_command(&self, branch_recreated: bool) -> GitCommand {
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
    pub(super) fn reset_command(&self, filter_query_stdout: &str) -> GitCommand {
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
    refuse_existing(cwd, path)?;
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

/// `ctx.fs.lstat(path) !== undefined` as the restoration asks it: an existing entry (even a dangling link) is
/// `WORKTREE_ALREADY_EXISTS`; absence passes; another failure is the provider's `FS_*` error.
fn refuse_existing(cwd: &std::path::Path, path: &str) -> Result<(), WorktreeError> {
    use std::io::ErrorKind;
    if path.trim().is_empty() {
        return Err(fs_error(
            "file_path must be a non-empty string".into(),
            "FS_NOT_FOUND",
        ));
    }
    let probe = display_path(cwd, &expand_home(path));
    match std::fs::symlink_metadata(&probe) {
        Ok(_) => Err(WorktreeError {
            message: format!("worktree path already exists: {path}"),
            code: "WORKTREE_ALREADY_EXISTS",
        }),
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {
            Ok(())
        }
        Err(error) => Err(errno_error("stat", &probe, &error)),
    }
}

/// One Git run as the host reports it: an exit code among the command's allowed codes, and its stdout.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GitOutput {
    pub exit_code: i32,
    pub stdout: String,
}

/// What [`restore_checkout`] needs from the host, all under the restoration's policy (`sourcePolicy`: the
/// session's mode and grants bounded by the source checkout `repository_root`).
pub trait RestoreHost {
    /// `gitRunner`: run `git_argv(<configured git>, command.args)` in `command.cwd` with
    /// `command.environment(<process env>)`; an exit code outside `command.allowed_exit_codes` is an error.
    fn run(&mut self, command: &GitCommand) -> Result<GitOutput, WorktreeError>;
    /// `gitScanner`: the same, streaming stdout to `on_field` one NUL-separated field at a time.
    fn scan(
        &mut self,
        command: &GitCommand,
        on_field: &mut dyn FnMut(&str),
    ) -> Result<(), WorktreeError>;
    /// `prepareDirectory`: run [`PREPARE_DIRECTORY`] (`<node> --input-type=module -e PREPARE_DIRECTORY <pool>
    /// <path>`) in `repository_root`; [`prepare_directory`] is the same steps in Rust.
    fn prepare_directory(
        &mut self,
        repository_root: &str,
        pool: &str,
        path: &str,
    ) -> Result<(), WorktreeError>;
    /// `onPhase`: `prepare` first, `checkout` before the populating reset.
    fn phase(&mut self, _phase: &str) {}
}

/// [`PREPARE_DIRECTORY`] in Rust: make the pool's parent, the pool (a new pool gets a `.gitignore` of `*`), the
/// checkout's parent, and the checkout directory itself, which must not exist.
pub fn prepare_directory(
    pool: &std::path::Path,
    destination: &std::path::Path,
) -> std::io::Result<()> {
    if let Some(parent) = pool.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let created = match std::fs::create_dir(pool) {
        Ok(()) => true,
        Err(error)
            if error.kind() == std::io::ErrorKind::AlreadyExists
                && std::fs::metadata(pool)?.is_dir() =>
        {
            false
        }
        Err(error) => return Err(error),
    };
    if created {
        use std::io::Write;
        std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(pool.join(".gitignore"))?
            .write_all(b"*\n")?;
    }
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::create_dir(destination)
}

/// `RestoredWorktree`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RestoredWorktree {
    pub path: String,
    pub branch_recreated: bool,
}

/// `registration(ctx, repositoryRoot, target, scan)` (removal.ts): the fields of the `git worktree list
/// --porcelain -z` entry whose path resolves (against `repository_root`) to `target`.
fn registration(
    host: &mut dyn RestoreHost,
    repository_root: &str,
    target: &std::path::Path,
) -> Result<Option<Vec<String>>, WorktreeError> {
    let mut entries: Vec<(String, Vec<String>)> = Vec::new();
    host.scan(
        &GitCommand::new(repository_root, &["worktree", "list", "--porcelain", "-z"]),
        &mut |field| {
            if let Some(path) = field.strip_prefix("worktree ") {
                entries.push((path.to_string(), vec![field.to_string()]));
            } else if !field.is_empty() {
                if let Some(last) = entries.last_mut() {
                    last.1.push(field.to_string());
                }
            }
        },
    )?;
    for (path, fields) in entries {
        if resolve_path(std::path::Path::new(repository_root), &path)? == target {
            return Ok(Some(fields));
        }
    }
    Ok(None)
}

/// `restoreCheckout` (index.ts:404): bring a removed worktree back at its recorded `path` on `branch`. After
/// [`restore_preflight`]: `check-ref-format` and the commit lookup; the registration scan, where a locked entry is
/// refused, the path is checked again (it may have reappeared) and a stale entry removed with `git worktree remove`;
/// `show-ref` decides whether the branch is recreated at `base_commit`; then the directory is prepared, the checkout
/// added without files, and populated by `reset --hard HEAD` with every configured filter disabled. A failure after
/// the checks names what is retained, keeping the cause's code.
pub fn restore_checkout(
    host: &mut dyn RestoreHost,
    cwd: &std::path::Path,
    directory: &str,
    path: &str,
    branch: &str,
    base_commit: &str,
    repository_root: &str,
) -> Result<RestoredWorktree, WorktreeError> {
    host.phase("prepare");
    let plan = restore_preflight(
        cwd,
        directory,
        path,
        branch,
        base_commit,
        repository_root,
        &mut |root| {
            host.run(&GitCommand::new(root, &["rev-parse", "--show-toplevel"]))
                .map(|output| output.stdout)
        },
    )?;
    let verify = plan.verify_commands();
    if host.run(&verify[0])?.exit_code != 0 {
        return Err(invalid("worktree branch must be a valid Git branch name"));
    }
    host.run(&verify[1])?;
    if let Some(fields) = registration(host, repository_root, plan.identity().target())? {
        if is_locked(&fields) {
            return Err(WorktreeError {
                message: format!("worktree is locked: {path}"),
                code: "WORKTREE_LOCKED",
            });
        }
        refuse_existing(cwd, path)?;
        host.run(&GitCommand::new(
            repository_root,
            &["worktree", "remove", "--", path],
        ))?;
    }
    let head = format!("refs/heads/{branch}");
    let existing = host.run(&GitCommand {
        allowed_exit_codes: vec![0, 1],
        ..GitCommand::new(repository_root, &["show-ref", "--verify", "--quiet", &head])
    })?;
    let branch_recreated = existing.exit_code != 0;
    let mut populate = || -> Result<(), WorktreeError> {
        let pool = resolve_path(std::path::Path::new(repository_root), directory)?;
        host.prepare_directory(repository_root, &pool.to_string_lossy(), path)?;
        host.run(&plan.add_command(branch_recreated))?;
        let query = host.run(&filter_query(path))?;
        host.phase("checkout");
        host.run(&plan.reset_command(&query.stdout))?;
        Ok(())
    };
    match populate() {
        Ok(()) => Ok(RestoredWorktree {
            path: path.to_string(),
            branch_recreated,
        }),
        Err(error) => Err(WorktreeError {
            message: format!(
                "Could not restore worktree {branch} at {path}. Any created checkout and branch are retained. {}",
                error.message
            ),
            code: error.code,
        }),
    }
}

/// `plugin:worktree/created` and `plugin:worktree/entered`.
pub const CREATED_RECORD: &str = "plugin:worktree/created";
pub const ENTERED_RECORD: &str = "plugin:worktree/entered";

/// The `worktree` projection state (version 2).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorktreeProjectionState {
    /// `{ worktree, owned }` in record order.
    pub created: Vec<(Value, bool)>,
    pub entered: Vec<Value>,
    pub inherited_event_count: u64,
}

fn strict(data: &Value, required: &[&str], optional: &[&str]) -> bool {
    let Value::Object(map) = data else {
        return false;
    };
    map.keys()
        .all(|k| required.contains(&k.as_str()) || optional.contains(&k.as_str()))
        && required.iter().all(|k| {
            map.get(*k)
                .and_then(Value::as_str)
                .is_some_and(|s| !s.is_empty())
        })
        && optional.iter().all(|k| match map.get(*k) {
            None => true,
            Some(v) => v.as_str().is_some_and(|s| !s.is_empty()),
        })
}

impl WorktreeProjectionState {
    pub fn init(inherited_event_count: u64) -> Self {
        Self {
            inherited_event_count,
            ..Self::default()
        }
    }

    /// `apply` for one plugin record (`type`, `seq`, `data`).
    pub fn apply(&mut self, record_type: &str, seq: u64, data: &Value) {
        if record_type == ENTERED_RECORD {
            if !strict(data, &["path", "repositoryRoot"], &["branch"]) {
                return;
            }
            let path = data["path"].clone();
            self.entered.retain(|e| e["path"] != path);
            self.entered.push(data.clone());
        } else if record_type == CREATED_RECORD {
            if !strict(
                data,
                &["path", "branch", "baseCommit", "repositoryRoot"],
                &[],
            ) {
                return;
            }
            self.created
                .push((data.clone(), seq >= self.inherited_event_count));
        }
    }
}

/// Resolve a path the way `ctx.fs.resolve` does for identity: the canonical (link-resolved) path when it exists,
/// else the lexical join.
fn resolve_identity(path: &std::path::Path) -> std::path::PathBuf {
    std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())
}

/// The fields of each record of `git worktree list --porcelain -z`, keyed by the recorded path (`registration`).
pub fn worktree_records(listing: &str) -> Vec<(String, Vec<String>)> {
    let mut entries: Vec<(String, Vec<String>)> = Vec::new();
    for field in listing.split('\0') {
        if let Some(path) = field.strip_prefix("worktree ") {
            entries.push((path.to_string(), vec![field.to_string()]));
        } else if !field.is_empty() {
            if let Some(last) = entries.last_mut() {
                last.1.push(field.to_string());
            }
        }
    }
    entries
}

/// `enterCheckout`'s target admission: the name must be a relative path, the target is resolved through links
/// inside the pool (`<repository_root>/<directory>`), a target that leaves the pool or is not a registered
/// worktree of the repository (`listing` is `git worktree list --porcelain -z`) is not found. Returns the
/// canonical target and its record's fields.
pub fn enter_target(
    repository_root: &str,
    directory: &str,
    name: &str,
    listing: &str,
) -> Result<(std::path::PathBuf, Vec<String>), WorktreeError> {
    if !relative_path(name) {
        return Err(invalid(
            "worktree name must be a relative path inside the worktree pool",
        ));
    }
    let root = std::path::Path::new(repository_root);
    let pool = resolve_identity(&root.join(directory));
    let target = resolve_identity(&pool.join(name));
    let not_found = || WorktreeError {
        message: format!(
            "cannot enter worktree {}: {} holds no registered worktree of that name",
            serde_json::to_string(name).expect("string"),
            pool.display()
        ),
        code: "WORKTREE_NOT_FOUND",
    };
    // A link that leaves the pool resolves outside it; only a directory inside the pool may become the workspace.
    if !(target.starts_with(&pool) && target != pool) {
        return Err(not_found());
    }
    for (path, fields) in worktree_records(listing) {
        if resolve_identity(&root.join(&path)) == target {
            return Ok((target, fields));
        }
    }
    Err(not_found())
}
