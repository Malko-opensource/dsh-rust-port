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

/// The Git argument lists of a creation after the checks, in order (`createCheckout`).
pub fn create_commands(
    repository_root: &str,
    branch: &str,
    path: &str,
    base_commit: &str,
) -> Vec<Vec<String>> {
    let s = |v: &[&str]| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
    vec![
        s(&["check-ref-format", &format!("refs/heads/{branch}")]),
        s(&["rev-parse", "--show-toplevel"]),
        s(&[
            "show-ref",
            "--verify",
            "--quiet",
            &format!("refs/heads/{branch}"),
        ]),
        s(&[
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
        ]),
        s(&[
            "--work-tree",
            path,
            "reset",
            "--hard",
            "--no-recurse-submodules",
            base_commit,
        ]),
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
