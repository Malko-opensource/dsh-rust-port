import os as _factory_os
# Parent folder of dsh-rust-port and dsh-rust-port-checks, from this file's location; run as text
# (python3 - / exec) it comes from DSH_FACTORY, which the calling shell script sets.
_factory_file = globals().get('__file__')
FACTORY = (_factory_os.path.realpath(_factory_os.path.join(_factory_os.path.dirname(_factory_os.path.abspath(_factory_file)), '../../..'))
           if _factory_file and _factory_os.path.isfile(_factory_file) else _factory_os.environ['DSH_FACTORY'])
p=f'{FACTORY}/dsh-rust-port/runtime/src/experimental/worktree/tests.rs'
s=open(p).read()
def rep(old,new,count=1):
    global s
    assert s.count(old)==count,(old[:90],s.count(old))
    s=s.replace(old,new)
rep('let reset = reset_command("/w", "HEAD", stdout);','let reset = create_reset_command("/w", "HEAD", stdout);')
rep('let reset = reset_command(path_text, base, &query_stdout);','let reset = create_reset_command(path_text, base, &query_stdout);')
rep('''    assert!(plan.reset_command("").args.contains(&"HEAD".to_string()));''','''    assert!(plan.reset_command("").args.contains(&"HEAD".to_string()));
    assert_eq!(plan.reset_command("").args.last().unwrap(), "HEAD");''')
rep('''    assert_eq!(
        simplified(PathBuf::from(r"\\\\?\\C:\\repo\\con.")),
        PathBuf::from(r"\\\\?\\C:\\repo\\con.")
    );''','''    // libuv strips the prefix unconditionally: no 260-byte cutoff, no component checks.
    assert_eq!(
        simplified(PathBuf::from(r"\\\\?\\C:\\repo\\con.")),
        PathBuf::from(r"C:\\repo\\con.")
    );
    let korean = format!(r"C:\\{}\\repo", "저장소".repeat(40));
    assert!(korean.len() > 260 && korean.encode_utf16().count() < 260);
    assert_eq!(
        simplified(PathBuf::from(format!(r"\\\\?\\{korean}"))),
        PathBuf::from(&korean)
    );
    assert_eq!(
        simplified(PathBuf::from(r"\\\\?\\Volume{0}\\x")),
        PathBuf::from(r"Volume{0}\\x")
    );''')
s+=r'''
// `path.win32.resolve(cwd, path)` recorded with Node 24.22.3 (exp-scripts/worktree/win32-resolve.mjs): drive-relative
// spellings resolve against the cwd of their drive, UNC and device roots, dots and mixed separators.
#[test]
fn windows_paths_resolve_as_node_does() {
    let record: serde_json::Value =
        serde_json::from_str(include_str!("win32_resolve_cases.json")).unwrap();
    assert_eq!(record["node"], "v24.22.3");
    let process_cwd = record["cwd"].as_str().unwrap();
    let mut mismatches = Vec::new();
    for case in record["cases"].as_array().unwrap() {
        let (cwd, path, expected) = (
            case[0].as_str().unwrap(),
            case[1].as_str().unwrap(),
            case[2].as_str().unwrap(),
        );
        let actual = win32_resolve(&[cwd, path], &|_| None, process_cwd);
        if actual != expected {
            mismatches.push(format!("{cwd:?} + {path:?}: {actual:?}, expected {expected:?}"));
        }
    }
    assert!(record["cases"].as_array().unwrap().len() > 100);
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    // A drive's own cwd (`=D:`) wins over the process cwd, unless it names another drive.
    assert_eq!(
        win32_resolve(&["C:\\repo", "D:pool"], &|d| (d == "D:").then(|| "D:\\dcwd".to_string()), "C:\\p"),
        "D:\\dcwd\\pool"
    );
    assert_eq!(
        win32_resolve(&["C:\\repo", "D:pool"], &|_| Some("E:\\other".to_string()), "C:\\p"),
        "D:\\pool"
    );
}

/// A host running the local Git, with a hook after the registration scan.
#[cfg(unix)]
struct LocalGit<'a> {
    after_scan: &'a mut dyn FnMut(),
    fail_prepare: bool,
    phases: Vec<String>,
    ran: Vec<Vec<String>>,
}

#[cfg(unix)]
impl RestoreHost for LocalGit<'_> {
    fn run(&mut self, command: &GitCommand) -> Result<GitOutput, WorktreeError> {
        let args: Vec<&str> = command.args.iter().map(String::as_str).collect();
        let argv = git_argv("git", &args);
        self.ran.push(command.args.clone());
        let mut process = std::process::Command::new(&argv[0]);
        process
            .args(&argv[1..])
            .current_dir(&command.cwd)
            .env_clear()
            .envs(command.environment(std::env::vars()));
        let output = process.output().expect("git runs");
        let code = output.status.code().unwrap_or(-1);
        if !command.allowed_exit_codes.contains(&code) {
            return Err(WorktreeError {
                message: format!(
                    "git {} exited with {code}: {}",
                    command.args.join(" "),
                    String::from_utf8_lossy(&output.stderr).trim()
                ),
                code: "WORKTREE_COMMAND_FAILED",
            });
        }
        Ok(GitOutput {
            exit_code: code,
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        })
    }

    fn scan(
        &mut self,
        command: &GitCommand,
        on_field: &mut dyn FnMut(&str),
    ) -> Result<(), WorktreeError> {
        let output = self.run(command)?;
        for field in output.stdout.split('\0') {
            on_field(field);
        }
        (self.after_scan)();
        Ok(())
    }

    fn prepare_directory(
        &mut self,
        _repository_root: &str,
        pool: &str,
        path: &str,
    ) -> Result<(), WorktreeError> {
        if self.fail_prepare {
            return Err(WorktreeError {
                message: "prepare refused".into(),
                code: "WORKTREE_COMMAND_FAILED",
            });
        }
        prepare_directory(std::path::Path::new(pool), std::path::Path::new(path)).map_err(|e| {
            WorktreeError {
                message: e.to_string(),
                code: "WORKTREE_COMMAND_FAILED",
            }
        })
    }

    fn phase(&mut self, phase: &str) {
        self.phases.push(phase.to_string());
    }
}

// removal.spec.ts 'restores the retained branch', 'restores over the identity checks', worktree.spec.ts 'does not
// remove a registration when its directory reappears', and index.ts:416's branch, lock and stale-entry steps, run
// end to end against a real repository.
#[cfg(unix)]
#[test]
fn restore_checkout_runs_the_whole_operation() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let root = base.join("repo");
    std::fs::create_dir(&root).unwrap();
    let id = ["-c", "user.name=fixture", "-c", "user.email=fixture@example.invalid"];
    let git_in = |cwd: &std::path::Path, args: &[&str]| {
        let mut all: Vec<&str> = id.to_vec();
        all.extend_from_slice(args);
        git_any(cwd, &all).trim().to_string()
    };
    git_in(&root, &["init", "-q", "-b", "main"]);
    std::fs::write(root.join("tracked.txt"), "base\n").unwrap();
    git_in(&root, &["add", "tracked.txt"]);
    git_in(&root, &["commit", "-q", "-m", "base"]);
    let base_commit = git_in(&root, &["rev-parse", "HEAD"]);
    let root_text = root.to_string_lossy().into_owned();
    let path = root.join(".worktrees").join("feature");
    let path_text = path.to_string_lossy().into_owned();
    git_in(&root, &["worktree", "add", "-q", "-b", "feature", &path_text, &base_commit]);
    std::fs::write(path.join("local.txt"), "local\n").unwrap();
    git_in(&path, &["add", "local.txt"]);
    git_in(&path, &["commit", "-q", "-m", "local"]);
    let head = git_in(&path, &["rev-parse", "HEAD"]);
    let mut nothing = || {};
    let mut host = |after: &mut dyn FnMut()| LocalGit {
        after_scan: unsafe { std::mem::transmute::<&mut dyn FnMut(), &'static mut dyn FnMut()>(after) },
        fail_prepare: false,
        phases: Vec::new(),
        ran: Vec::new(),
    };
    let restore = |host: &mut LocalGit, path: &str, branch: &str| {
        restore_checkout(host, &root, ".worktrees", path, branch, &base_commit, &root_text)
    };

    // A removed checkout comes back on its retained branch, files populated.
    git_in(&root, &["worktree", "remove", &path_text]);
    let mut h = host(&mut nothing);
    assert_eq!(
        restore(&mut h, &path_text, "feature").unwrap(),
        RestoredWorktree { path: path_text.clone(), branch_recreated: false }
    );
    assert_eq!(h.phases, ["prepare", "checkout"]);
    assert_eq!(git_in(&path, &["rev-parse", "HEAD"]), head);
    assert_eq!(std::fs::read_to_string(path.join("local.txt")).unwrap(), "local\n");

    // Outside the pool is refused before any change.
    let mut h = host(&mut nothing);
    let outside = root.join("outside-pool").to_string_lossy().into_owned();
    assert!(restore(&mut h, &outside, "feature")
        .unwrap_err()
        .message
        .contains("canonical directory inside the configured pool"));

    // A deleted directory leaves a stale registration, which is removed before the add.
    std::fs::remove_dir_all(&path).unwrap();
    let mut h = host(&mut nothing);
    assert!(!restore(&mut h, &path_text, "feature").unwrap().branch_recreated);
    assert!(h.ran.iter().any(|a| a[..2] == ["worktree".to_string(), "remove".to_string()]));

    // The directory reappearing after the scan is refused and the registration kept.
    std::fs::remove_dir_all(&path).unwrap();
    let reappear = path.clone();
    let mut make = move || std::fs::create_dir(&reappear).unwrap();
    let mut h = host(&mut make);
    let error = restore(&mut h, &path_text, "feature").unwrap_err();
    assert_eq!(
        (error.code, error.message.as_str()),
        ("WORKTREE_ALREADY_EXISTS", format!("worktree path already exists: {path_text}").as_str())
    );
    assert!(git_in(&root, &["worktree", "list", "--porcelain"]).contains(&format!("worktree {path_text}")));
    std::fs::remove_dir(&path).unwrap();

    // A locked registration is refused.
    git_in(&root, &["worktree", "lock", &path_text]);
    let mut h = host(&mut nothing);
    let error = restore(&mut h, &path_text, "feature").unwrap_err();
    assert_eq!((error.code, error.message), ("WORKTREE_LOCKED", format!("worktree is locked: {path_text}")));
    git_in(&root, &["worktree", "unlock", &path_text]);
    git_in(&root, &["worktree", "prune"]);

    // A deleted branch is recreated at the base commit.
    git_in(&root, &["branch", "-D", "feature"]);
    let mut h = host(&mut nothing);
    assert!(restore(&mut h, &path_text, "feature").unwrap().branch_recreated);
    assert_eq!(git_in(&path, &["rev-parse", "HEAD"]), base_commit);
    assert_eq!(git_in(&path, &["branch", "--show-current"]), "feature");

    // check-ref-format refuses a name `relativePath` admits.
    git_in(&root, &["worktree", "remove", &path_text]);
    let mut h = host(&mut nothing);
    let error = restore(&mut h, &path_text, "a..b").unwrap_err();
    assert_eq!(error.message, "worktree branch must be a valid Git branch name");

    // A failure after the checks names what is retained and keeps the cause's code.
    let mut h = host(&mut nothing);
    h.fail_prepare = true;
    let error = restore(&mut h, &path_text, "feature").unwrap_err();
    assert_eq!(error.code, "WORKTREE_COMMAND_FAILED");
    assert_eq!(
        error.message,
        format!("Could not restore worktree feature at {path_text}. Any created checkout and branch are retained. prepare refused")
    );
}
'''
open(p,'w').write(s)
