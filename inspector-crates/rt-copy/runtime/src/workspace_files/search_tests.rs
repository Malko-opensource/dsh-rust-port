use super::*;

#[test]
fn source_path_depth_ancestor_dedup_and_independent_limits() {
    let mut matches = Matches::new(&"SRC/App".encode_utf16().collect::<Vec<_>>(), 2.0);
    assert!(matches.add(b"src/app/main.ts"));
    assert!(matches.add(b"lib/src/App.ts"));
    assert!(!matches.add(b"third"));
    let result = finish(
        matches,
        2,
        process::Run {
            code: Some(1),
            signal: None,
            stopped: true,
            stderr: vec![],
        },
    )
    .unwrap();
    assert!(result.f_truncated && result.f_incomplete);
    assert_eq!(
        result
            .f_matches
            .iter()
            .map(|m| String::from_utf16_lossy(&m.f_path.0))
            .collect::<Vec<_>>(),
        ["src/app", "lib/src/App.ts"]
    );
}

fn request(query: &str, hidden: bool, ignore: bool, excluded: &[&str]) -> SearchRequest {
    SearchRequest {
        f_query: query.into(),
        f_includeHidden: hidden,
        f_respectGitignore: ignore,
        f_excludedPaths: excluded.iter().map(|&s| WireText::from(s)).collect(),
    }
}

#[test]
fn argument_order_literal_exclusions_and_no_ambient_configuration() {
    let args = arguments(&request("x", true, false, &["[x]", "sub/!{x}", "a*?\\b"]));
    let actual: Vec<_> = args
        .iter()
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    assert_eq!(
        actual,
        [
            "--no-config",
            "--files",
            "--sort=path",
            "--null",
            "--path-separator=/",
            "--hidden",
            "--no-ignore",
            "--glob=!.git",
            "--glob=!.svn",
            "--glob=!.hg",
            "--glob=!.bzr",
            "--glob=!.jj",
            "--glob=!.sl",
            r"--glob=!\[x\]",
            r"--glob=!/sub/\!\{x\}",
            r"--glob=!a\*\?\\b"
        ]
    );
    let defaults = arguments(&request("x", false, true, &[]));
    assert!(!defaults
        .iter()
        .any(|s| s == "--no-ignore" || s == "--hidden"));
    assert!(forward_env(OsStr::new("GIT_CONFIG_GLOBAL")));
    assert!(!forward_env(OsStr::new("dsh_private")));
    assert!(!forward_env(OsStr::new("something_pAssWord")));
}

#[test]
fn utf16_order_invalid_utf8_and_partial_exit_are_preserved() {
    let mut set = Matches::new(&[35], 5.0);
    for record in [
        "lib/#dir/child".as_bytes(),
        "#\u{e000}".as_bytes(),
        "#\u{10000}".as_bytes(),
        b"#\xff",
        b"lib/#dir/second",
    ] {
        assert!(set.add(record));
    }
    let result = finish(
        set,
        4,
        process::Run {
            code: Some(2),
            signal: None,
            stopped: false,
            stderr: vec![],
        },
    )
    .unwrap();
    assert!(result.f_incomplete && !result.f_truncated);
    let paths: Vec<_> = result
        .f_matches
        .iter()
        .map(|m| String::from_utf16_lossy(&m.f_path.0))
        .collect();
    assert_eq!(paths, ["#\u{10000}", "#\u{e000}", "#\u{fffd}", "lib/#dir"]);
    assert_eq!(result.f_matches.last().unwrap().f_type, Kind::V1);
    let mut set = Matches::new(&[0xd800], 1.0);
    set.add("\u{10000}".as_bytes());
    assert_eq!(set.entries.len(), 1);
}

#[test]
fn ordinary_exit_and_signal_classification_preserve_trimmed_diagnostic() {
    for (code, signal) in [(Some(3), None), (None, Some("SIGTERM")), (None, None)] {
        let result = finish(
            Matches::new(&[97], 2.0),
            2,
            process::Run {
                code,
                signal,
                stopped: false,
                stderr: b"  reason\r\n".to_vec(),
            },
        );
        let Failure::Remote(f) = result.unwrap_err() else {
            panic!("expected remote error")
        };
        let msg = String::from_utf16_lossy(&f.message.0);
        assert!(msg.ends_with("check the subprocess provider: reason"));
        assert!(msg.contains(&format!(
            "code {} and signal {}",
            code.map_or("null".into(), |v| v.to_string()),
            signal.unwrap_or("null")
        )));
    }
    for code in [0, 1] {
        let reply = finish(
            Matches::new(&[97], 1.0),
            1,
            process::Run {
                code: Some(code),
                signal: None,
                stopped: false,
                stderr: vec![],
            },
        )
        .unwrap();
        assert!(!reply.f_incomplete && !reply.f_truncated);
    }
}

#[test]
fn partial_limit_settings_inherit_all_other_defaults() {
    let limits: SearchLimits = serde_json::from_str(r#"{"maxResults":3}"#).unwrap();
    assert_eq!(limits.max_results, 3.0);
    assert_eq!(
        [
            limits.max_entries,
            limits.grace_ms,
            limits.timeout_ms,
            limits.stderr_max_bytes
        ],
        [100000.0, 3000.0, 30000.0, 65536.0]
    );
    limits.validate().unwrap();
    for limits in [
        SearchLimits {
            timeout_ms: 2147483648.0,
            ..limits.clone()
        },
        SearchLimits {
            max_entries: 0.0,
            ..limits.clone()
        },
        SearchLimits {
            stderr_max_bytes: 1.5,
            ..limits
        },
    ] {
        assert!(limits.validate().is_err());
    }
}

#[cfg(windows)]
#[test]
fn packaged_rg_walks_with_native_ignores_and_excludes_links_and_empty_directories() {
    const CHILD: &str = "WORKSPACE_SEARCH_TEST_PRIVATE_HOME";
    if std::env::var_os(CHILD).is_none() {
        let home = tempfile::tempdir().unwrap();
        fs::write(
            home.path().join(".gitconfig"),
            b"[core]\nexcludesFile = ~/.global-ignore\n",
        )
        .unwrap();
        fs::write(home.path().join(".global-ignore"), b"global-needle.txt\n").unwrap();
        let config = home.path().join("ripgrep-config");
        fs::write(&config, b"--glob=!**\n").unwrap();
        let name="workspace_files::search::tests::packaged_rg_walks_with_native_ignores_and_excludes_links_and_empty_directories";
        let child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", name, "--nocapture"])
            .env(CHILD, "1")
            .env("HOME", home.path())
            .env("USERPROFILE", home.path())
            .env("XDG_CONFIG_HOME", home.path())
            .env_remove("GIT_CONFIG_GLOBAL")
            .env("RIPGREP_CONFIG_PATH", config)
            .output()
            .unwrap();
        assert!(
            child.status.success(),
            "{} {}",
            String::from_utf8_lossy(&child.stdout),
            String::from_utf8_lossy(&child.stderr)
        );
        return;
    }
    let rg = Path::new(env!("CARGO_MANIFEST_DIR")).join("../node_modules/.dsh-ripgrep/bin/rg.exe");
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("workspace");
    fs::create_dir_all(&root).unwrap();
    for path in [
        ".git/needle",
        "nested/[x]/needle",
        "global-needle.txt",
        "outer/needle.ok",
        "outer/needle.log",
        ".hidden/needle.txt",
        "empty-needle/.placeholder",
    ] {
        let p = root.join(path);
        fs::create_dir_all(p.parent().unwrap()).unwrap();
        fs::write(p, b"").unwrap();
    }
    fs::remove_file(root.join("empty-needle/.placeholder")).unwrap();
    fs::write(root.join(".gitignore"), b"*.log\n").unwrap();
    let outside = temp.path().join("outside");
    fs::create_dir(&outside).unwrap();
    fs::write(outside.join("needle"), b"").unwrap();
    junction::create(&outside, root.join("link")).unwrap();
    let discover = |hidden, respect| {
        let req = request("needle", hidden, respect, &["[x]"]);
        let reply = execute(
            &rg,
            &root,
            &req,
            &req.f_query.0,
            &SearchLimits::default(),
            &|| false,
        )
        .unwrap();
        assert!(!reply.f_incomplete && !reply.f_truncated);
        reply
            .f_matches
            .iter()
            .map(|m| String::from_utf16_lossy(&m.f_path.0))
            .collect::<Vec<_>>()
    };
    assert_eq!(discover(false, true), ["outer/needle.ok"]);
    assert_eq!(
        discover(true, false),
        [
            "global-needle.txt",
            ".hidden/needle.txt",
            "outer/needle.log",
            "outer/needle.ok"
        ]
    );
}

#[cfg(windows)]
#[test]
fn cancellation_after_stdout_terminates_the_windows_process_range() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let shell = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
        .join("System32/WindowsPowerShell/v1.0/powershell.exe");
    let dir = tempfile::tempdir().unwrap();
    use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
    use windows_sys::Win32::{
        Foundation::WAIT_OBJECT_0,
        System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
    };
    let args=["-NoProfile","-NonInteractive","-Command",
        "$p=Start-Process -FilePath (Get-Process -Id $PID).Path -ArgumentList '-NoProfile -Command Start-Sleep 30' -PassThru; [Console]::Write($p.Id.ToString() + [char]0); [Console]::Out.Flush(); Start-Sleep 30"].map(OsString::from);
    let cancel = AtomicBool::new(false);
    let mut descendant = None;
    let run = process::run(
        &shell,
        dir.path(),
        &args,
        &SearchLimits::default(),
        Instant::now() + Duration::from_secs(15),
        &|| cancel.load(Ordering::Acquire),
        |line| {
            let pid = std::str::from_utf8(line).unwrap().parse::<u32>().unwrap();
            let h = unsafe { OpenProcess(PROCESS_SYNCHRONIZE, 0, pid) };
            assert!(!h.is_null());
            descendant = Some(unsafe { OwnedHandle::from_raw_handle(h) });
            cancel.store(true, Ordering::Release);
            true
        },
    )
    .unwrap();
    assert!(run.code.is_some_and(|code| code != 0));
    let descendant = descendant.expect("child published its descendant PID before cancellation");
    assert_eq!(
        unsafe { WaitForSingleObject(descendant.as_raw_handle(), 0) },
        WAIT_OBJECT_0
    );
}

#[cfg(windows)]
#[test]
fn deadline_and_missing_packaged_executable_use_the_search_failure_carrier() {
    let dir = tempfile::tempdir().unwrap();
    let req = request("a", false, true, &[]);
    let missing = dir.path().join("missing-rg.exe");
    let Failure::Remote(error) = execute(
        &missing,
        dir.path(),
        &req,
        &req.f_query.0,
        &SearchLimits::default(),
        &|| false,
    )
    .unwrap_err() else {
        panic!("expected remote error")
    };
    assert!(
        String::from_utf16_lossy(&error.message.0).contains("execute the packaged ripgrep binary")
    );
    let cancelled = execute(
        &missing,
        dir.path(),
        &req,
        &req.f_query.0,
        &SearchLimits::default(),
        &|| true,
    )
    .unwrap_err();
    assert!(matches!(cancelled, Failure::Cancelled));
    let Failure::Remote(error) = execute_until(
        &missing,
        dir.path(),
        &req,
        &req.f_query.0,
        &SearchLimits::default(),
        &|| false,
        Instant::now(),
    )
    .unwrap_err() else {
        panic!("expected timeout")
    };
    assert_eq!(error.message, WireText::from(contract::TIMEOUT));
}
