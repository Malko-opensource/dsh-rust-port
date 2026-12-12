import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/worktree/spec.rs'
s=open(p).read()
def rep(old,new,count=1):
    global s
    assert s.count(old)==count,(old[:90],s.count(old))
    s=s.replace(old,new)
for name in ['pub fn verify_commands','pub fn add_command','pub fn reset_command(&self']:
    rep('    '+name, '    '+name.replace('pub fn','pub(super) fn'))
rep('''/// A restoration whose checks passed. Only [`restore_preflight`] makes one, and the restoring Git commands are
/// built from it, so no restore command exists without a successful preflight.''','''/// A restoration whose checks passed. Only [`restore_preflight`] makes one, and only [`restore_checkout`] builds
/// the restoring Git commands from it.''')
# factor existence probe
rep('''    let probe = display_path(cwd, &expand_home(path));
    match std::fs::symlink_metadata(&probe) {
        Ok(_) => {
            return Err(WorktreeError {
                message: format!("worktree path already exists: {path}"),
                code: "WORKTREE_ALREADY_EXISTS",
            })
        }
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => {}
        Err(error) => return Err(errno_error("stat", &probe, &error)),
    }''','''    refuse_existing(cwd, path)?;''')
rep('''    use std::io::ErrorKind;
    if path.trim().is_empty() {
        return Err(fs_error(
            "file_path must be a non-empty string".into(),
            "FS_NOT_FOUND",
        ));
    }
    refuse_existing(cwd, path)?;''','''    refuse_existing(cwd, path)?;''')
anchor='/// `plugin:worktree/created` and `plugin:worktree/entered`.'
new=r'''/// `ctx.fs.lstat(path) !== undefined` as the restoration asks it: an existing entry (even a dangling link) is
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
        Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) => Ok(()),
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
pub fn prepare_directory(pool: &std::path::Path, destination: &std::path::Path) -> std::io::Result<()> {
    if let Some(parent) = pool.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let created = match std::fs::create_dir(pool) {
        Ok(()) => true,
        Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists && std::fs::metadata(pool)?.is_dir() => false,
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

'''
s=s.replace(anchor,new+anchor,1)
open(p,'w').write(s)
