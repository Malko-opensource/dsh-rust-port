//! Cases from `packages/experimental/worktree/tests/worktree.spec.ts` that need no Git process.

use super::spec::*;
use super::tool::*;
use serde_json::json;

#[test]
fn names_a_generated_worktree_after_the_uuid_in_the_session_id() {
    let name = generated_worktree_name(
        "dsh-",
        "session-6B1F02C4-61de-44ee-813f-1191894bc2c5",
        |n| vec![0xab; n],
    );
    assert_eq!(name, "dsh-6b1f02c4-abab");
    assert_eq!(
        generated_worktree_name("p-", "plain", |n| vec![1; n]),
        "p-01010101"
    );
}

#[test]
fn refuses_invalid_requests_before_any_command() {
    let generated = || "dsh-gen".to_string();
    assert!(resolve(Some("../escape"), None, None, generated)
        .unwrap_err()
        .message
        .contains("relative Git branch"));
    assert!(resolve(Some("-x"), None, None, generated).is_err());
    assert!(resolve(None, Some(""), None, generated)
        .unwrap_err()
        .message
        .contains("from must name"));
    assert_eq!(
        resolve(Some("local"), Some("main"), Some(true), generated)
            .unwrap_err()
            .code,
        "WORKTREE_INVALID_ARGUMENT"
    );
    assert_eq!(
        resolve(None, None, None, generated).unwrap(),
        WorktreeSpec {
            branch: "dsh-gen".into(),
            revision: "HEAD".into(),
            fetch: false
        }
    );
    assert!(
        relative_path("a/b")
            && !relative_path("a//b")
            && !relative_path("a:b")
            && !relative_path("a\\b")
    );
}

#[test]
fn fetches_from_the_longest_remote_that_owns_the_ref() {
    let args = remote_fetch("origin\nteam\nteam/fork\n", "refs/remotes/team/fork/main").unwrap();
    assert_eq!(args[7], "team/fork");
    assert_eq!(args[8], "+refs/heads/main:refs/remotes/team/fork/main");
    for from in ["refs/remotes/gone/main", "refs/remotes/origin/"] {
        let err = remote_fetch("origin\n", from).unwrap_err();
        assert!(err.message.contains(from));
    }
}

#[test]
fn reads_worktree_records_and_projects_creations() {
    let fields = vec![
        "worktree /r/.agents/worktrees/x".to_string(),
        "branch refs/heads/x".into(),
        "locked reason".into(),
    ];
    assert_eq!(branch_of(&fields).as_deref(), Some("x"));
    assert!(is_locked(&fields));
    assert_eq!(
        git_argv("git", &["status"])[..5],
        [
            "git",
            "-c",
            "core.hooksPath=/dev/null",
            "-c",
            "core.fsmonitor=false"
        ]
    );
    let mut state = WorktreeProjectionState::init(2);
    let created = json!({ "path": "/w", "branch": "b", "baseCommit": "c", "repositoryRoot": "/r" });
    state.apply(CREATED_RECORD, 1, &created);
    state.apply(CREATED_RECORD, 2, &created);
    state.apply(
        CREATED_RECORD,
        3,
        &json!({ "path": "/w", "branch": "b", "baseCommit": "c", "repositoryRoot": "/r", "x": 1 }),
    );
    assert_eq!(
        state.created,
        vec![(created.clone(), false), (created, true)]
    );
    state.apply(
        ENTERED_RECORD,
        4,
        &json!({ "path": "/e", "repositoryRoot": "/r" }),
    );
    state.apply(
        ENTERED_RECORD,
        5,
        &json!({ "path": "/e", "branch": "t", "repositoryRoot": "/r" }),
    );
    assert_eq!(
        state.entered,
        vec![json!({ "path": "/e", "branch": "t", "repositoryRoot": "/r" })]
    );
    assert!(within("/r", "/r/a", '/') && !within("/r", "/ra", '/'));
}

#[test]
fn plans_enter_worktree() {
    assert_eq!(
        enter_plan(Some("x"), None),
        EnterPlan::EnterThenCreate { name: "x".into() }
    );
    assert_eq!(
        enter_plan(Some("x"), Some("main")),
        EnterPlan::Create {
            name: Some("x".into()),
            from: Some("main".into())
        }
    );
    assert_eq!(tool_declarations()[1]["name"], "exit_worktree");
}

#[test]
fn filter_overrides_cover_every_configured_driver_once() {
    let stdout = "filter.lfs.clean\0filter.lfs.smudge\0filter.some.nested.driver.required\0filter.x=y.process\0filter.lfs.unused\0filter..clean\0";
    let overrides = filter_overrides(stdout);
    assert_eq!(
        overrides[0],
        ("GIT_CONFIG_COUNT".to_string(), "12".to_string())
    );
    let keys: Vec<&str> = overrides
        .iter()
        .filter(|(k, _)| k.starts_with("GIT_CONFIG_KEY_"))
        .map(|(_, v)| v.as_str())
        .collect();
    assert_eq!(
        &keys[..4],
        [
            "filter.lfs.clean",
            "filter.lfs.smudge",
            "filter.lfs.process",
            "filter.lfs.required"
        ]
    );
    assert_eq!(keys[4], "filter.some.nested.driver.clean");
    assert_eq!(keys[8], "filter.x=y.clean");
    assert_eq!(
        overrides[8],
        ("GIT_CONFIG_VALUE_3".to_string(), "false".to_string())
    );
    assert_eq!(
        filter_overrides(""),
        [("GIT_CONFIG_COUNT".to_string(), "0".to_string())]
    );
    let reset = create_reset_command("/w", "HEAD", stdout);
    assert_eq!(reset.args.last().unwrap(), "HEAD");
    assert_eq!(reset.env, overrides);
    let env = reset.environment([
        ("GIT_CONFIG_COUNT".to_string(), "9".to_string()),
        ("GIT_DIR".to_string(), "/x".to_string()),
        ("PATH".to_string(), "/bin".to_string()),
    ]);
    assert!(env.iter().all(|(k, _)| k != "GIT_DIR"));
    assert_eq!(
        env.iter().filter(|(k, _)| k == "GIT_CONFIG_COUNT").count(),
        1
    );
}

/// A fixture Git call, as harness.ts `git()` runs it: hooks off and no system or global configuration, so the
/// host's own settings (e.g. a global `filter.lfs.process` from `git lfs install` on CI runners) cannot change
/// the fixture. The product's commands go through [`git`] with the ambient configuration, as in the original.
#[cfg(unix)]
fn fixture_git(cwd: &std::path::Path, args: &[&str]) -> std::process::Output {
    let mut argv = vec!["-c", "core.hooksPath=/dev/null"];
    argv.extend_from_slice(args);
    let isolated = [
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", ""),
        ("GIT_CONFIG_PARAMETERS", ""),
        ("GIT_CONFIG_COUNT", "0"),
    ]
    .map(|(k, v)| (k.to_string(), v.to_string()));
    git(cwd, &argv, &isolated)
}

#[cfg(unix)]
fn git(cwd: &std::path::Path, args: &[&str], env: &[(String, String)]) -> std::process::Output {
    let mut command = std::process::Command::new("git");
    command.current_dir(cwd).args(args);
    for key in GIT_ENV_CLEARED {
        command.env_remove(key);
    }
    for (k, v) in env {
        command.env(k, v);
    }
    let output = command.output().expect("git runs");
    assert!(
        output.status.success() || args[if args[0] == "-c" { 2 } else { 0 }] == "config",
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    output
}

// checkout-safety.spec.ts:24-49: required clean and smudge filters named `some.nested.driver`, `x=y` and `lfs`
// do not run during the planned checkout, the committed bytes are checked out, and `.git/config` is unchanged.
#[cfg(unix)]
#[test]
fn checkout_plan_disables_required_filters_without_changing_config() {
    for driver in ["some.nested.driver", "x=y", "lfs"] {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonicalize().unwrap();
        let committed = if driver == "lfs" {
            format!(
                "version https://git-lfs.github.com/spec/v1\noid sha256:{}\nsize 8\n",
                "0".repeat(64)
            )
        } else {
            "initial\n".to_string()
        };
        for args in [
            &["init", "-q", "-b", "main"][..],
            &["config", "core.autocrlf", "false"],
            &["config", "user.name", "Worktree fixture"],
            &["config", "user.email", "worktree@example.invalid"],
            &["config", "commit.gpgSign", "false"],
        ] {
            fixture_git(&root, args);
        }
        std::fs::write(root.join("tracked.txt"), &committed).unwrap();
        std::fs::write(
            root.join(".gitattributes"),
            format!("*.txt filter={driver} -text\n"),
        )
        .unwrap();
        fixture_git(&root, &["add", ".gitattributes", "tracked.txt"]);
        fixture_git(&root, &["commit", "-q", "-m", "attributes"]);
        let marker = root.join("filter-executed");
        let command = format!(
            "sh -c 'printf \"executed\\n\" >> \"{}\"; printf \"filtered\\n\"; cat'",
            marker.display()
        );
        for (attribute, value) in [
            ("clean", command.as_str()),
            ("smudge", command.as_str()),
            ("required", "true"),
            ("unused", "preserved"),
        ] {
            fixture_git(
                &root,
                &["config", &format!("filter.{driver}.{attribute}"), value],
            );
        }
        let configuration = std::fs::read(root.join(".git/config")).unwrap();
        // Control: an ordinary checkout runs the filter.
        let control = root.join("ordinary-checkout");
        fixture_git(
            &root,
            &[
                "worktree",
                "add",
                "-q",
                "-b",
                "ordinary",
                control.to_str().unwrap(),
            ],
        );
        assert!(std::fs::read_to_string(&marker)
            .unwrap()
            .contains("executed"));
        assert_eq!(
            std::fs::read_to_string(control.join("tracked.txt")).unwrap(),
            format!("filtered\n{committed}")
        );
        std::fs::remove_file(&marker).unwrap();

        let path = root.join("pool").join("unfiltered");
        std::fs::create_dir_all(&path).unwrap();
        let path_text = path.to_str().unwrap();
        let root_text = root.to_str().unwrap();
        let base = String::from_utf8(fixture_git(&root, &["rev-parse", "HEAD"]).stdout).unwrap();
        let base = base.trim();
        let mut query_stdout = String::new();
        for step in create_commands(root_text, "unfiltered", path_text, base)
            .into_iter()
            .skip(3)
        {
            let out = git(
                std::path::Path::new(&step.cwd),
                &step.args.iter().map(String::as_str).collect::<Vec<_>>(),
                &step.env,
            );
            query_stdout = String::from_utf8(out.stdout).unwrap();
        }
        let reset = create_reset_command(path_text, base, &query_stdout);
        git(
            &path,
            &reset.args.iter().map(String::as_str).collect::<Vec<_>>(),
            &reset.env,
        );

        assert!(!marker.exists(), "{driver}: the filter ran");
        assert_eq!(
            std::fs::read_to_string(path.join("tracked.txt")).unwrap(),
            committed
        );
        assert_eq!(
            std::fs::read(root.join(".git/config")).unwrap(),
            configuration
        );
    }
}

// The compiled schemas, recorded from core/tools/src/schema.ts at 841f76d (descriptions elided in the record).
#[test]
fn declarations_carry_the_compiled_object_rooted_schemas() {
    let tools = tool_declarations();
    let enter = &tools[0];
    assert_eq!(enter["parameters"]["type"], "object");
    assert!(enter["parameters"].get("required").is_none());
    let keys: Vec<&String> = enter["parameters"]["properties"]
        .as_object()
        .unwrap()
        .keys()
        .collect();
    assert_eq!(keys, ["name", "from"]);
    assert_eq!(
        enter["output"],
        json!({"type":"object","additionalProperties":false,"properties":{"path":{"type":"string"},"branch":{"type":"string"},"baseCommit":{"type":"string"},"repositoryRoot":{"type":"string"},"created":{"type":"boolean"}},"required":["path","repositoryRoot","created"]})
    );
    assert_eq!(
        tools[1]["parameters"],
        json!({"type":"object","properties":{}})
    );
    assert_eq!(
        tools[1]["output"],
        json!({"type":"object","additionalProperties":false,"properties":{"path":{"type":"string"},"branch":{"type":"string"},"baseCommit":{"type":"string"},"repositoryRoot":{"type":"string"}},"required":["path","repositoryRoot"]})
    );
}

// worktree.spec.ts:161: a name outside the pool, an unregistered directory, and a link that leaves the pool.
#[cfg(unix)]
#[test]
fn refuses_names_outside_the_pool_unregistered_directories_and_escaping_links() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    for args in [
        &["init", "-q", "-b", "main"][..],
        &["config", "user.name", "f"],
        &["config", "user.email", "f@example.invalid"],
        &["config", "commit.gpgSign", "false"],
    ] {
        fixture_git(&root, args);
    }
    std::fs::write(root.join("tracked.txt"), "initial\n").unwrap();
    fixture_git(&root, &["add", "tracked.txt"]);
    fixture_git(&root, &["commit", "-q", "-m", "initial"]);
    let pool = root.join(".agents/worktrees");
    std::fs::create_dir_all(pool.join("plain")).unwrap();
    let outside = root.join("elsewhere");
    fixture_git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "elsewhere",
            outside.to_str().unwrap(),
        ],
    );
    std::os::unix::fs::symlink(&outside, pool.join("redirect")).unwrap();
    fixture_git(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "inside",
            pool.join("inside").to_str().unwrap(),
        ],
    );
    let listing =
        String::from_utf8(fixture_git(&root, &["worktree", "list", "--porcelain", "-z"]).stdout)
            .unwrap();
    let root_text = root.to_str().unwrap();
    for name in [
        "",
        ".",
        "..",
        "../elsewhere",
        "plain/../redirect",
        "/elsewhere",
        "a\\b",
        "c:d",
    ] {
        let error = enter_target(root_text, ".agents/worktrees", name, &listing).unwrap_err();
        assert_eq!(
            (error.code, error.message.as_str()),
            (
                "WORKTREE_INVALID_ARGUMENT",
                "worktree name must be a relative path inside the worktree pool"
            )
        );
    }
    for name in ["missing", "plain", "redirect"] {
        let error = enter_target(root_text, ".agents/worktrees", name, &listing).unwrap_err();
        assert_eq!(error.code, "WORKTREE_NOT_FOUND");
        assert_eq!(
            error.message,
            format!(
                "cannot enter worktree \"{name}\": {} holds no registered worktree of that name",
                pool.display()
            )
        );
    }
    let (target, fields) =
        enter_target(root_text, ".agents/worktrees", "inside", &listing).unwrap();
    assert_eq!(target, pool.join("inside"));
    assert_eq!(branch_of(&fields).as_deref(), Some("inside"));
}

fn git_any(cwd: &std::path::Path, args: &[&str]) -> String {
    let mut command = std::process::Command::new("git");
    command.current_dir(cwd).args(args);
    for key in GIT_ENV_CLEARED {
        command.env_remove(key);
    }
    let output = command.output().expect("git runs");
    assert!(output.status.success(), "git {args:?}");
    String::from_utf8_lossy(&output.stdout).into_owned()
}

// index.ts:404-416 and removal.ts `checkoutIdentity`: restoration only accepts the canonical name of a directory
// inside the configured pool of a checkout that is still its repository's top level; the restoring commands exist
// only on a successful preflight. Runs on every platform with Git (links only where the test can make them).
#[test]
fn restoration_requires_the_checkout_identity() {
    let dir = tempfile::tempdir().unwrap();
    let base = simplified(dir.path().canonicalize().unwrap());
    let root = base.join("repo");
    std::fs::create_dir(&root).unwrap();
    git_any(&root, &["init", "-q"]);
    std::fs::create_dir(root.join("sub")).unwrap();
    let text = |p: &std::path::Path| p.to_string_lossy().into_owned();
    let root_text = text(&root);
    let mut top = |cwd: &str| -> Result<String, WorktreeError> {
        Ok(git_any(
            std::path::Path::new(cwd),
            &["rev-parse", "--show-toplevel"],
        ))
    };
    let commit = "a".repeat(40);
    let inside = text(&root.join(".worktrees").join("feature"));
    let plan = restore_preflight(
        &root,
        ".worktrees",
        &inside,
        "feature",
        &commit,
        &root_text,
        &mut top,
    )
    .unwrap();
    assert_eq!(plan.identity().root(), root.as_path());
    assert_eq!(
        plan.identity().target(),
        root.join(".worktrees").join("feature").as_path()
    );
    assert_eq!(
        plan.add_command(true).args[plan.add_command(true).args.len() - 3..],
        ["--".to_string(), inside.clone(), commit.clone()]
    );
    assert_eq!(
        plan.add_command(false).args[plan.add_command(false).args.len() - 2..],
        [inside.clone(), "feature".to_string()]
    );
    assert!(plan.reset_command("").args.contains(&"HEAD".to_string()));
    assert_eq!(plan.reset_command("").args.last().unwrap(), "HEAD");
    assert_eq!(plan.verify_commands()[0].allowed_exit_codes, vec![0, 1]);

    let refused = "worktree restoration must use a canonical directory inside the configured pool of the source checkout root";
    for (path, repository_root) in [
        (text(&root.join("elsewhere")), root_text.clone()),
        (text(&root.join(".worktrees")), root_text.clone()),
        (".worktrees/relative".to_string(), root_text.clone()),
        (
            text(&root.join("sub").join(".worktrees").join("x")),
            text(&root.join("sub")),
        ),
    ] {
        let error = restore_preflight(
            &root,
            ".worktrees",
            &path,
            "feature",
            &commit,
            &repository_root,
            &mut top,
        )
        .unwrap_err();
        assert_eq!(
            (error.code, error.message.as_str()),
            ("WORKTREE_INVALID_ARGUMENT", refused),
            "{path}"
        );
    }
    // `..` is not collapsed before the filesystem sees it: across a missing directory it is an error.
    let crossing = format!("{root_text}/.worktrees/../.worktrees/x");
    if !cfg!(windows) {
        let error = restore_preflight(
            &root,
            ".worktrees",
            &crossing,
            "feature",
            &commit,
            &root_text,
            &mut top,
        )
        .unwrap_err();
        assert_eq!(error.code, "FS_NOT_FOUND", "{error:?}");
        assert!(error
            .message
            .ends_with("parent traversal crosses a missing directory"));
    }
    // A regular file as a parent is a filesystem error, not absence.
    std::fs::write(root.join("file"), "x").unwrap();
    let through_file = text(&root.join("file").join("child"));
    let error = restore_preflight(
        &root,
        ".worktrees",
        &through_file,
        "feature",
        &commit,
        &root_text,
        &mut top,
    )
    .unwrap_err();
    assert_eq!(error.code, "FS_NOT_FOUND", "{error:?}");
    assert!(error
        .message
        .ends_with("a parent path segment is not a directory"));
    assert_eq!(
        restore_preflight(
            &root,
            ".worktrees",
            &root_text,
            "feature",
            &commit,
            &root_text,
            &mut top
        )
        .unwrap_err()
        .code,
        "WORKTREE_ALREADY_EXISTS"
    );
    assert_eq!(
        restore_preflight(
            &root,
            ".worktrees",
            &inside,
            "-x",
            &commit,
            &root_text,
            &mut top
        )
        .unwrap_err()
        .message,
        "worktree branch must be a relative Git branch name"
    );
    assert_eq!(
        restore_preflight(
            &root,
            ".worktrees",
            &inside,
            "feature",
            "abc",
            &root_text,
            &mut top
        )
        .unwrap_err()
        .message,
        "worktree baseCommit must be a full commit object name"
    );
}

// fsio.ts `resolveLocalTarget` on POSIX: links resolve before `..` takes their parent, and only ENOENT continues the
// ancestor walk (a link loop or an unreadable directory stops it).
#[cfg(unix)]
#[test]
fn identity_resolution_is_physical_and_strict() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().canonicalize().unwrap();
    let root = base.join("repo");
    std::fs::create_dir_all(root.join(".worktrees")).unwrap();
    std::fs::create_dir_all(base.join("elsewhere").join("deep")).unwrap();
    std::os::unix::fs::symlink(
        base.join("elsewhere").join("deep"),
        root.join(".worktrees").join("hop"),
    )
    .unwrap();
    // Physically `hop/..` is `elsewhere`, lexically it would be `.worktrees`.
    assert_eq!(
        resolve_path(&root, ".worktrees/hop/../x").unwrap(),
        base.join("elsewhere").join("x")
    );
    assert_eq!(
        resolve_path(&root, ".worktrees/hop/new/leaf").unwrap(),
        base.join("elsewhere").join("deep").join("new").join("leaf")
    );
    std::os::unix::fs::symlink(root.join("loop"), root.join("loop")).unwrap();
    let error = resolve_path(&root, "loop/x").unwrap_err();
    assert_eq!(error.code, "FS_IO_ERROR", "{error:?}");
    let sealed = root.join("sealed");
    std::fs::create_dir_all(sealed.join("inner")).unwrap();
    std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o000)).unwrap();
    let denied = resolve_path(&root, "sealed/inner/x");
    let probe = std::fs::canonicalize(sealed.join("inner"));
    std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o755)).unwrap();
    // Root can read a 000 directory; the check only holds where the OS refuses.
    if probe.is_err() {
        assert_eq!(denied.unwrap_err().code, "FS_PERMISSION_DENIED");
    }
    let mut top =
        |_: &str| -> Result<String, WorktreeError> { panic!("no Git after a filesystem error") };
    std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o000)).unwrap();
    let preflight = restore_preflight(
        &root,
        ".worktrees",
        &format!("{}/sealed/inner/x", root.display()),
        "feature",
        &"a".repeat(40),
        &root.to_string_lossy(),
        &mut top,
    );
    std::fs::set_permissions(&sealed, std::fs::Permissions::from_mode(0o755)).unwrap();
    if probe.is_err() {
        assert_eq!(preflight.unwrap_err().code, "FS_PERMISSION_DENIED");
    }
}

#[test]
fn verbatim_windows_paths_are_simplified() {
    use std::path::PathBuf;
    assert_eq!(
        simplified(PathBuf::from(r"\\?\C:\repo\x")),
        PathBuf::from(r"C:\repo\x")
    );
    assert_eq!(
        simplified(PathBuf::from(r"\\?\UNC\server\share\x")),
        PathBuf::from(r"\\server\share\x")
    );
    // libuv strips the prefix unconditionally: no 260-byte cutoff, no component checks.
    assert_eq!(
        simplified(PathBuf::from(r"\\?\C:\repo\con.")),
        PathBuf::from(r"C:\repo\con.")
    );
    let korean = format!(r"C:\{}\repo", "저장소".repeat(40));
    assert!(korean.len() > 260 && korean.encode_utf16().count() < 260);
    assert_eq!(
        simplified(PathBuf::from(format!(r"\\?\{korean}"))),
        PathBuf::from(&korean)
    );
    assert_eq!(
        simplified(PathBuf::from(r"\\?\Volume{0}\x")),
        PathBuf::from(r"Volume{0}\x")
    );
    assert_eq!(simplified(PathBuf::from("/usr/x")), PathBuf::from("/usr/x"));
}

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
            mismatches.push(format!(
                "{cwd:?} + {path:?}: {actual:?}, expected {expected:?}"
            ));
        }
    }
    assert!(record["cases"].as_array().unwrap().len() > 100);
    assert!(mismatches.is_empty(), "{}", mismatches.join("\n"));
    // A drive's own cwd (`=D:`) wins over the process cwd, unless it names another drive.
    assert_eq!(
        win32_resolve(
            &["C:\\repo", "D:pool"],
            &|d| (d == "D:").then(|| "D:\\dcwd".to_string()),
            "C:\\p"
        ),
        "D:\\dcwd\\pool"
    );
    assert_eq!(
        win32_resolve(
            &["C:\\repo", "D:pool"],
            &|_| Some("E:\\other".to_string()),
            "C:\\p"
        ),
        "D:\\pool"
    );
}

/// A host running the local Git, with a hook after the registration scan.
#[cfg(unix)]
struct LocalGit<'a> {
    after_scan: Box<dyn FnMut() + 'a>,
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
    let id = [
        "-c",
        "user.name=fixture",
        "-c",
        "user.email=fixture@example.invalid",
    ];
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
    git_in(
        &root,
        &[
            "worktree",
            "add",
            "-q",
            "-b",
            "feature",
            &path_text,
            &base_commit,
        ],
    );
    std::fs::write(path.join("local.txt"), "local\n").unwrap();
    git_in(&path, &["add", "local.txt"]);
    git_in(&path, &["commit", "-q", "-m", "local"]);
    let head = git_in(&path, &["rev-parse", "HEAD"]);
    fn host<'a>(after: impl FnMut() + 'a) -> LocalGit<'a> {
        LocalGit {
            after_scan: Box::new(after),
            fail_prepare: false,
            phases: Vec::new(),
            ran: Vec::new(),
        }
    }
    let nothing = || {};
    let restore = |host: &mut LocalGit, path: &str, branch: &str| {
        restore_checkout(
            host,
            &root,
            ".worktrees",
            path,
            branch,
            &base_commit,
            &root_text,
        )
    };

    // A removed checkout comes back on its retained branch, files populated.
    git_in(&root, &["worktree", "remove", &path_text]);
    let mut h = host(nothing);
    assert_eq!(
        restore(&mut h, &path_text, "feature").unwrap(),
        RestoredWorktree {
            path: path_text.clone(),
            branch_recreated: false
        }
    );
    assert_eq!(h.phases, ["prepare", "checkout"]);
    assert_eq!(git_in(&path, &["rev-parse", "HEAD"]), head);
    assert_eq!(
        std::fs::read_to_string(path.join("local.txt")).unwrap(),
        "local\n"
    );

    // Outside the pool is refused before any change.
    let mut h = host(nothing);
    let outside = root.join("outside-pool").to_string_lossy().into_owned();
    assert!(restore(&mut h, &outside, "feature")
        .unwrap_err()
        .message
        .contains("canonical directory inside the configured pool"));

    // A deleted directory leaves a stale registration, which is removed before the add.
    std::fs::remove_dir_all(&path).unwrap();
    let mut h = host(nothing);
    assert!(
        !restore(&mut h, &path_text, "feature")
            .unwrap()
            .branch_recreated
    );
    assert!(h
        .ran
        .iter()
        .any(|a| a[..2] == ["worktree".to_string(), "remove".to_string()]));

    // The directory reappearing after the scan is refused and the registration kept.
    std::fs::remove_dir_all(&path).unwrap();
    let reappear = path.clone();
    let mut h = host(move || std::fs::create_dir(&reappear).unwrap());
    let error = restore(&mut h, &path_text, "feature").unwrap_err();
    assert_eq!(
        (error.code, error.message.as_str()),
        (
            "WORKTREE_ALREADY_EXISTS",
            format!("worktree path already exists: {path_text}").as_str()
        )
    );
    assert!(git_in(&root, &["worktree", "list", "--porcelain"])
        .contains(&format!("worktree {path_text}")));
    std::fs::remove_dir(&path).unwrap();

    // A locked registration is refused.
    git_in(&root, &["worktree", "lock", &path_text]);
    let mut h = host(nothing);
    let error = restore(&mut h, &path_text, "feature").unwrap_err();
    assert_eq!(
        (error.code, error.message),
        (
            "WORKTREE_LOCKED",
            format!("worktree is locked: {path_text}")
        )
    );
    git_in(&root, &["worktree", "unlock", &path_text]);
    git_in(&root, &["worktree", "prune"]);

    // A deleted branch is recreated at the base commit.
    git_in(&root, &["branch", "-D", "feature"]);
    let mut h = host(nothing);
    assert!(
        restore(&mut h, &path_text, "feature")
            .unwrap()
            .branch_recreated
    );
    assert_eq!(git_in(&path, &["rev-parse", "HEAD"]), base_commit);
    assert_eq!(git_in(&path, &["branch", "--show-current"]), "feature");

    // check-ref-format refuses a name `relativePath` admits.
    git_in(&root, &["worktree", "remove", &path_text]);
    let mut h = host(nothing);
    let error = restore(&mut h, &path_text, "a..b").unwrap_err();
    assert_eq!(
        error.message,
        "worktree branch must be a valid Git branch name"
    );

    // A failure after the checks names what is retained and keeps the cause's code.
    let mut h = host(nothing);
    h.fail_prepare = true;
    let error = restore(&mut h, &path_text, "feature").unwrap_err();
    assert_eq!(error.code, "WORKTREE_COMMAND_FAILED");
    assert_eq!(
        error.message,
        format!("Could not restore worktree feature at {path_text}. Any created checkout and branch are retained. prepare refused")
    );
}
