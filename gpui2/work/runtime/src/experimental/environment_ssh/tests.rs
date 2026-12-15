//! Cases from `packages/experimental/environment-ssh/tests/{openssh,bootstrap,loader-composition}.spec.ts`. The
//! bootstrap cases run the real installer script with the host's Node through `/bin/sh`, as the original does.

use super::*;
use serde_json::json;

#[test]
fn quotes_shell_words_and_option_paths() {
    assert_eq!(
        shell_quote("/opt/it's here/daemon.js"),
        "'/opt/it'\\''s here/daemon.js'"
    );
    assert_eq!(
        ssh_option_quote("/home/me/known hosts").unwrap(),
        "\"/home/me/known hosts\""
    );
    assert_eq!(
        ssh_option_quote("/a\"b").unwrap_err().message,
        "OpenSSH option paths cannot contain double quotes: /a\"b"
    );
    let command = remote_command(
        "/opt/node here",
        "/opt/it's here/daemon.js",
        "expected-digest",
    );
    assert!(command.contains(&format!(
        "exec {} {} {}",
        shell_quote("/opt/node here"),
        shell_quote("--input-type=module"),
        shell_quote("-e")
    )));
    assert!(command.contains(
        &["/opt/it's here/daemon.js", "serve", "--stdio"]
            .map(shell_quote)
            .join(" ")
    ));
    assert!(command.contains("expected-digest"));
}

#[test]
fn describes_the_end_of_the_ssh_process() {
    assert_eq!(
        describe_end(
            "box",
            Ok((Some(255), None)),
            "Host key verification failed.\n"
        ),
        "ssh to box exited with code 255: Host key verification failed."
    );
    assert_eq!(
        describe_end("box", Ok((None, Some("SIGTERM"))), ""),
        "ssh to box exited with SIGTERM"
    );
    assert_eq!(
        describe_end("box", Err("spawn ENOENT"), ""),
        "ssh to box failed: spawn ENOENT"
    );
    assert_eq!(
        describe_end("box", Err("gone"), "x"),
        "ssh to box failed: gone: x"
    );
}

/// What `path.join` gives for a home-relative path under a rooted POSIX-style home: the same text on POSIX, and
/// on Windows `path.win32.join` spells every separator `\`.
fn joined(posix: &str) -> String {
    if cfg!(windows) {
        posix.replace('/', "\\")
    } else {
        posix.to_owned()
    }
}

#[test]
fn validates_configuration_and_derives_metadata() {
    let config =
        Config::parse(&json!({ "host": "build-box", "configFile": "~/.ssh/cfg" })).unwrap();
    assert_eq!(
        config.info(),
        ("ssh-build-box".to_string(), "build-box".to_string())
    );
    assert_eq!(
        config.ssh_argv("/home/me"),
        ["ssh", "-F", &joined("/home/me/.ssh/cfg")]
    );
    assert_eq!(
        (config.kill_grace_ms, config.max_output_bytes),
        (2000, 65536)
    );
    assert!(Config::parse(&json!({ "host": "-oProxyCommand=x" }))
        .unwrap_err()
        .contains("host must not start with a dash"));
    assert!(
        Config::parse(&json!({ "host": "h", "ssh": ["ssh", "-o", "x"] }))
            .unwrap_err()
            .contains("tool prefixes must not contain options")
    );
    assert!(Config::parse(&json!({ "host": "h", "daemonPath": "rel" }))
        .unwrap_err()
        .contains("daemonPath must be an absolute path on the destination"));
    assert!(
        Config::parse(&json!({ "host": "h", "knownHostsFile": "rel" }))
            .unwrap_err()
            .contains("knownHostsFile must be an absolute path")
    );
    assert!(Config::parse(&json!({})).unwrap_err().contains("\"host\""));
}

#[test]
fn resolves_destinations_from_ssh_g() {
    let out = "hostname 10.0.0.5\nport 2222\nport 9\nuserknownhostsfile ~/.ssh/known_hosts ~/.ssh/known_hosts2\nglobalknownhostsfile none\n";
    let d = parse_destination("box", out, "/home/me");
    assert_eq!(d.known_hosts_name, "[10.0.0.5]:2222");
    assert_eq!(
        d.user_known_hosts_files,
        [
            joined("/home/me/.ssh/known_hosts"),
            joined("/home/me/.ssh/known_hosts2")
        ]
    );
    assert!(d.global_known_hosts_files.is_empty());
    let alias = parse_destination("box", "hostkeyalias pinned\n", "/h");
    assert_eq!(
        (
            alias.hostname.as_str(),
            alias.port.as_str(),
            alias.known_hosts_name.as_str()
        ),
        ("box", "22", "pinned")
    );
    assert_eq!(
        parse_fingerprint("256 SHA256:abc/def= box (ED25519)\n"),
        Some(("SHA256:abc/def=".to_string(), "ED25519".to_string()))
    );
    assert_eq!(parse_fingerprint("SHA256:x box (RSA)"), None);
}

fn keys_runner(
    known: bool,
) -> impl FnMut(&[String], &[String], Option<&str>) -> Result<CommandResult, SshError> {
    move |tool, args, input| {
        if tool[0] == "ssh-keygen" && args[0] == "-F" {
            return Ok(CommandResult {
                exit_code: Some(if known { 0 } else { 1 }),
                stdout: if known {
                    "# Host found".into()
                } else {
                    String::new()
                },
                stderr: String::new(),
            });
        }
        if tool[0] == "ssh-keygen" {
            let kind = input.unwrap().split(' ').nth(1).unwrap().to_string();
            return Ok(CommandResult {
                exit_code: Some(0),
                stdout: format!("256 SHA256:{kind}-print box ({kind})\n"),
                stderr: String::new(),
            });
        }
        Ok(CommandResult {
            exit_code: Some(255),
            stdout: String::new(),
            stderr: "Permission denied".into(),
        })
    }
}

// loader-composition.spec.ts: pinned host keys are recorded without asking; unknown keys need confirmation.
#[test]
fn trusts_pinned_or_confirmed_host_keys_only() {
    let config =
        Config::parse(&json!({ "host": "box", "hostKeys": ["SHA256:ssh-ed25519-print"] })).unwrap();
    let destination = parse_destination("box", "port 2200\n", "/h");
    let scratch_text = "box ssh-ed25519 AAAA\n# comment\nbox ssh-rsa BBBB\n";
    let mut fetch = |run: &mut CommandRunner<'_>| {
        fetch_host_keys(
            run,
            &config.ssh,
            &config.ssh_keygen,
            "box",
            &destination,
            "/tmp/k.fetch",
            &mut |_| scratch_text.to_string(),
        )
    };
    let mut run = keys_runner(false);
    let decided = trust(
        &mut run,
        &config,
        "/state/known_hosts",
        &destination,
        &mut fetch,
        None,
    )
    .unwrap();
    assert_eq!(
        decided,
        Trust::Record(vec!["[box]:2200 ssh-ed25519 AAAA".to_string()])
    );
    let mut run = keys_runner(true);
    assert_eq!(
        trust(&mut run, &config, "/k", &destination, &mut fetch, None).unwrap(),
        Trust::Known
    );

    let unpinned = Config::parse(&json!({ "host": "box" })).unwrap();
    let mut fetch = |run: &mut CommandRunner<'_>| {
        fetch_host_keys(
            run,
            &unpinned.ssh,
            &unpinned.ssh_keygen,
            "box",
            &destination,
            "/tmp/k.fetch",
            &mut |_| scratch_text.to_string(),
        )
    };
    let mut run = keys_runner(false);
    let error = trust(&mut run, &unpinned, "/k", &destination, &mut fetch, None).unwrap_err();
    assert_eq!(error.code, "ENVIRONMENT_SSH_HOST_KEY_UNTRUSTED");
    assert_eq!(error.message, "SSH host key of [box]:2200 is not trusted. After verifying it on the host, add its fingerprint to hostKeys:\nssh-ed25519 SHA256:ssh-ed25519-print\nssh-rsa SHA256:ssh-rsa-print");
    let mut asked = Vec::new();
    let mut confirm = |q: &Confirmation| {
        asked.push((q.hostname.clone(), q.port, q.keys.len()));
        true
    };
    let mut run = keys_runner(false);
    assert_eq!(
        trust(
            &mut run,
            &unpinned,
            "/k",
            &destination,
            &mut fetch,
            Some(&mut confirm)
        )
        .unwrap(),
        Trust::Record(vec![
            "[box]:2200 ssh-ed25519 AAAA".into(),
            "[box]:2200 ssh-rsa BBBB".into()
        ])
    );
    assert_eq!(asked, [("box".to_string(), 2200.0, 2)]);
    let mut run = keys_runner(false);
    let empty = fetch_host_keys(
        &mut run,
        &unpinned.ssh,
        &unpinned.ssh_keygen,
        "box",
        &destination,
        "/s",
        &mut |_| String::new(),
    )
    .unwrap_err();
    assert_eq!(
        empty.message,
        "ssh could not fetch the host key of box: Permission denied"
    );
}

#[test]
fn reads_the_daemon_banner() {
    let source = "// dsh-environment-daemon {\"version\":\"1.2.3\",\"protocol\":3,\"node\":\"^24.22.3 || >=26.13.1\"}\nbody\n";
    let bundle = load_daemon(source).unwrap();
    assert_eq!((bundle.version.as_str(), bundle.protocol), ("1.2.3", 3));
    assert_eq!(bundle.digest.len(), 64);
    for bad in [
        "no banner\n",
        "// dsh-environment-daemon {}\n",
        "// dsh-environment-daemon {\"version\":\"1\",\"protocol\":3,\"node\":\"x\"}",
    ] {
        assert_eq!(
            load_daemon(bad).unwrap_err().code,
            "ENVIRONMENT_SSH_BOOTSTRAP_FAILED"
        );
    }
}

#[cfg(unix)]
mod bootstrap {
    use super::super::*;
    use std::io::Write;
    use std::path::{Path, PathBuf};
    use std::process::{Command, Stdio};

    const METADATA: &str =
        "{\"version\":\"1.2.3-test\",\"protocol\":2,\"node\":\"^24.22.3 || >=26.13.1\"}";

    fn source() -> String {
        format!("{METADATA_PREFIX}{METADATA}\nthrow new Error('daemon source must never execute during bootstrap')\n")
    }

    fn node_on_path() -> Option<String> {
        let out = Command::new("/bin/sh")
            .args(["-c", "command -v node"])
            .output()
            .ok()?;
        let path = String::from_utf8(out.stdout).ok()?.trim().to_string();
        (!path.is_empty()).then_some(path)
    }

    struct Fixture {
        _dir: tempfile::TempDir,
        root: PathBuf,
        node: String,
        daemon: String,
        calls: Vec<Option<String>>,
    }

    impl Fixture {
        fn new(node_version: &str) -> Self {
            let host_node = node_on_path()
                .expect("the bootstrap tests run the remote script with a `node` on PATH");
            let dir = tempfile::tempdir().expect("fixture setup");
            let root = dir.path().canonicalize().expect("fixture setup");
            let preload = root.join("supported.cjs");
            std::fs::write(
                &preload,
                format!(
                    "Object.defineProperty(process.versions, 'node', {{ value: {} }})\n",
                    serde_json::to_string(node_version).unwrap()
                ),
            )
            .expect("fixture setup");
            let node = root.join("node executable's path");
            std::fs::write(
                &node,
                format!(
                    "#!/bin/sh\nexec {} --require {} \"$@\"\n",
                    shell_quote(&host_node),
                    shell_quote(preload.to_str().expect("UTF-8 path"))
                ),
            )
            .expect("fixture setup");
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&node, std::fs::Permissions::from_mode(0o700))
                .expect("fixture setup");
            let daemon = root.join("daemon folder's path").join("daemon.js");
            Self {
                _dir: dir,
                node: node.to_str().expect("UTF-8 path").to_string(),
                daemon: daemon.to_str().expect("UTF-8 path").to_string(),
                root,
                calls: Vec::new(),
            }
        }

        fn bootstrap(&mut self, bundle: &DaemonBundle) -> Result<String, SshError> {
            let calls = &mut self.calls;
            let mut run = |command: &str, input: Option<&str>| -> Result<CommandResult, String> {
                calls.push(input.map(str::to_string));
                execute(command, input)
            };
            bootstrap_daemon(
                &mut run,
                "test-box",
                &self.node,
                Some(&self.daemon),
                bundle,
                &|| None,
            )
        }
    }

    fn execute(command: &str, input: Option<&str>) -> Result<CommandResult, String> {
        let mut child = Command::new("/bin/sh")
            .args(["-c", command])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        let mut stdin = child.stdin.take().unwrap();
        let data = input.unwrap_or_default().to_string();
        let writer = std::thread::spawn(move || {
            let _ = stdin.write_all(data.as_bytes());
        });
        let output = child.wait_with_output().map_err(|e| e.to_string())?;
        let _ = writer.join();
        Ok(CommandResult {
            exit_code: output.status.code(),
            stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        })
    }

    fn mode(path: &Path) -> u32 {
        use std::os::unix::fs::PermissionsExt;
        std::fs::metadata(path).unwrap().permissions().mode() & 0o777
    }

    // bootstrap.spec.ts: 'uploads an absent daemon privately, then reuses identical bytes without an upload'.
    #[test]
    fn uploads_an_absent_daemon_then_reuses_identical_bytes() {
        let mut f = Fixture::new("24.22.3");
        let bundle = load_daemon(&source()).unwrap();
        assert_eq!(f.bootstrap(&bundle).unwrap(), f.daemon);
        assert_eq!(std::fs::read_to_string(&f.daemon).unwrap(), source());
        assert_eq!(mode(Path::new(&f.daemon)), 0o600);
        assert_eq!(mode(&f.root.join("daemon folder's path")), 0o700);
        assert_eq!(f.calls, [None, Some(source())]);
        f.bootstrap(&bundle).unwrap();
        assert_eq!(f.calls.len(), 3);
        assert_eq!(f.calls[2], None);
    }

    // 'upgrades a lower daemon version and preserves newer or invalid versions'.
    #[test]
    fn upgrades_lower_versions_and_preserves_newer_or_invalid_ones() {
        let mut f = Fixture::new("24.22.3");
        let bundle = load_daemon(&source()).unwrap();
        std::fs::create_dir_all(f.root.join("daemon folder's path")).unwrap();
        for version in ["1.0.0", "1.2.3-alpha.1"] {
            std::fs::write(&f.daemon, source().replace("1.2.3-test", version)).unwrap();
            assert_eq!(f.bootstrap(&bundle).unwrap(), f.daemon);
            assert_eq!(std::fs::read_to_string(&f.daemon).unwrap(), source());
        }
        for version in ["2.0.0", "invalid"] {
            let existing = source().replace("1.2.3-test", version);
            std::fs::write(&f.daemon, &existing).unwrap();
            assert_eq!(
                f.bootstrap(&bundle).unwrap_err().code,
                "ENVIRONMENT_SSH_DAEMON_INCOMPATIBLE"
            );
            assert_eq!(std::fs::read_to_string(&f.daemon).unwrap(), existing);
        }
    }

    // 'preserves a preexisting daemon with ...' and 'rejects directories and symlinks without replacing them'.
    #[test]
    fn preserves_unrecognized_daemons_directories_and_symlinks() {
        let mut f = Fixture::new("24.22.3");
        let bundle = load_daemon(&source()).unwrap();
        std::fs::create_dir_all(f.root.join("daemon folder's path")).unwrap();
        for existing in [
            "process.exit(99)\n".to_string(),
            source().replace("\"protocol\":2", "\"protocol\":3"),
            format!("{}// other build\n", source()),
            "// dsh-environment-daemon {\n".to_string(),
            source().replace("\"protocol\":2", "\"extra\":true,\"protocol\":2"),
        ] {
            std::fs::write(&f.daemon, &existing).unwrap();
            f.calls.clear();
            assert_eq!(
                f.bootstrap(&bundle).unwrap_err().code,
                "ENVIRONMENT_SSH_DAEMON_INCOMPATIBLE"
            );
            assert_eq!(std::fs::read_to_string(&f.daemon).unwrap(), existing);
            assert_eq!(f.calls.len(), 1);
        }
        std::fs::remove_file(&f.daemon).unwrap();
        let target = f.root.join("target.js");
        std::fs::write(&target, source()).unwrap();
        std::os::unix::fs::symlink(&target, &f.daemon).unwrap();
        assert_eq!(
            f.bootstrap(&bundle).unwrap_err().code,
            "ENVIRONMENT_SSH_DAEMON_INCOMPATIBLE"
        );
        assert_eq!(std::fs::read_link(&f.daemon).unwrap(), target);
    }

    // 'refuses to execute bytes replaced after bootstrap'.
    #[test]
    fn refuses_to_execute_bytes_replaced_after_bootstrap() {
        let mut f = Fixture::new("24.22.3");
        let executable = format!("{METADATA_PREFIX}{METADATA}\nprocess.stdout.write('original')\n");
        let bundle = load_daemon(&executable).unwrap();
        f.bootstrap(&bundle).unwrap();
        let command = remote_command(&f.node, &f.daemon, &bundle.digest);
        assert_eq!(execute(&command, None).unwrap().stdout, "original");
        std::fs::write(&f.daemon, executable.replace("'original'", "'replacement'")).unwrap();
        let refused = execute(&command, None).unwrap();
        assert_ne!(refused.exit_code, Some(0));
        assert_eq!(refused.stdout, "");
        assert!(refused
            .stderr
            .contains("Execution daemon changed after bootstrap"));
    }

    // 'preserves another installer lock and permits retry after its release'.
    #[test]
    fn preserves_another_installer_lock() {
        let mut f = Fixture::new("24.22.3");
        let bundle = load_daemon(&source()).unwrap();
        std::fs::create_dir_all(f.root.join("daemon folder's path")).unwrap();
        let older = source().replace("1.2.3-test", "1.0.0");
        std::fs::write(&f.daemon, &older).unwrap();
        let lock = format!("{}.install-lock", f.daemon);
        std::fs::create_dir(&lock).unwrap();
        let error = f.bootstrap(&bundle).unwrap_err();
        assert_eq!(error.code, "ENVIRONMENT_SSH_BOOTSTRAP_FAILED");
        assert!(error.message.contains("installation is busy"));
        assert_eq!(std::fs::read_to_string(&f.daemon).unwrap(), older);
        std::fs::remove_dir(&lock).unwrap();
        f.bootstrap(&bundle).unwrap();
        assert_eq!(std::fs::read_to_string(&f.daemon).unwrap(), source());
    }

    // 'classifies a missing configured Node executable', 'rejects unsupported Node', 'accepts supported Node'.
    #[test]
    fn classifies_node_presence_and_version() {
        let mut f = Fixture::new("24.22.3");
        let bundle = load_daemon(&source()).unwrap();
        f.node = f.root.join("absent-node").to_str().unwrap().to_string();
        let error = f.bootstrap(&bundle).unwrap_err();
        assert_eq!(error.code, "ENVIRONMENT_SSH_NODE_NOT_FOUND");
        assert!(error.message.contains("test-box"));
        assert_eq!(f.calls.len(), 1);
        for version in ["24.22.2", "25.0.0", "26.13.0"] {
            let mut f = Fixture::new(version);
            let error = f.bootstrap(&bundle).unwrap_err();
            assert_eq!(error.code, "ENVIRONMENT_SSH_NODE_UNSUPPORTED", "{version}");
            assert!(error.message.contains(version));
            assert_eq!(f.calls.len(), 1);
        }
        for version in ["24.23.0", "26.13.1", "27.0.0"] {
            let mut f = Fixture::new(version);
            f.bootstrap(&bundle).unwrap();
            assert_eq!(std::fs::read_to_string(&f.daemon).unwrap(), source());
        }
    }
}

// bootstrap.ts `bootstrapDaemon` over scripted responses: `semver.valid` refuses loose versions before upload, the
// strict response schemas refuse unknown fields, and an abort between phases stops before the upload.
#[test]
fn bootstrap_refuses_loose_versions_unknown_fields_and_aborted_phases() {
    let bundle = DaemonBundle {
        source: "x".into(),
        version: "1.2.0".into(),
        protocol: 3,
        node: ">=22".into(),
        digest: "d".into(),
    };
    let reply = |value: Value| CommandResult {
        exit_code: Some(0),
        stdout: value.to_string(),
        stderr: String::new(),
    };
    let existing = |version: &str| json!({ "status": "existing", "daemonPath": "/d", "nodeVersion": "24.0.0", "version": version, "protocol": 3, "digest": "old" });
    for (version, uploads) in [
        ("=1.0.0", false),
        ("v1.0.0", true),
        ("1.0", false),
        ("1.0.0-01", false),
        ("1.0.0+build-x", true),
        (" 1.0.0 ", true),
        ("1.3.0", false),
    ] {
        let mut calls = 0;
        let mut run = |_: &str, input: Option<&str>| -> Result<CommandResult, String> {
            calls += 1;
            Ok(if input.is_some() {
                reply(json!({ "status": "ready", "daemonPath": "/d", "nodeVersion": "24.0.0" }))
            } else {
                reply(existing(version))
            })
        };
        let result = bootstrap_daemon(&mut run, "h", "node", None, &bundle, &|| None);
        assert_eq!(result.is_ok(), uploads, "{version}: {result:?}");
        if !uploads {
            assert_eq!(
                result.unwrap_err().code,
                "ENVIRONMENT_SSH_DAEMON_INCOMPATIBLE"
            );
            assert_eq!(calls, 1);
        }
    }
    let mut run = |_: &str, _: Option<&str>| -> Result<CommandResult, String> {
        Ok(reply(
            json!({ "status": "missing", "daemonPath": "/d", "nodeVersion": "24.0.0", "extra": 1 }),
        ))
    };
    let error = bootstrap_daemon(&mut run, "h", "node", None, &bundle, &|| None).unwrap_err();
    assert_eq!(error.code, "ENVIRONMENT_SSH_BOOTSTRAP_FAILED");
    let mut run = |_: &str, _: Option<&str>| -> Result<CommandResult, String> {
        Ok(reply(
            json!({ "status": "error", "code": "ENVIRONMENT_SSH_DEPENDENCY_MISSING", "message": "m", "nodeVersion": "24.0.0" }),
        ))
    };
    assert_eq!(
        bootstrap_daemon(&mut run, "h", "node", None, &bundle, &|| None)
            .unwrap_err()
            .code,
        "ENVIRONMENT_SSH_DEPENDENCY_MISSING"
    );

    let aborted = std::cell::Cell::new(false);
    let mut uploads = 0;
    let mut run = |_: &str, input: Option<&str>| -> Result<CommandResult, String> {
        uploads += usize::from(input.is_some());
        aborted.set(true);
        Ok(reply(
            json!({ "status": "missing", "daemonPath": "/d", "nodeVersion": "24.0.0" }),
        ))
    };
    let reason = || aborted.get().then(|| "stopped".to_string());
    let error = bootstrap_daemon(&mut run, "h", "node", None, &bundle, &reason).unwrap_err();
    assert_eq!(
        (error.code, error.message.as_str(), uploads),
        ("", "stopped", 0)
    );
    let mut never = |_: &str, _: Option<&str>| -> Result<CommandResult, String> {
        panic!("no phase runs after an abort")
    };
    assert_eq!(
        bootstrap_daemon(&mut never, "h", "node", None, &bundle, &|| Some(
            "early".into()
        ))
        .unwrap_err()
        .message,
        "early"
    );
}

/// `semver.lt` from npm `semver` 7.8.5 (the pinned package's), recorded with Node 26.13.1: numeric prerelease
/// identifiers compare as Numbers, and the first differing identifier decides even when the Numbers are equal.
#[test]
fn prerelease_order_follows_npm_semver() {
    for (a, b, lt) in [
        ("1.0.0-18446744073709551616", "1.0.0-1", false),
        ("1.0.0-1", "1.0.0-18446744073709551616", true),
        ("1.0.0-9007199254740993", "1.0.0-9007199254740992", false),
        ("1.0.0-9007199254740992", "1.0.0-9007199254740993", false),
        (
            "1.0.0-9007199254740993.1",
            "1.0.0-9007199254740992.2",
            false,
        ),
        (
            "1.0.0-9007199254740992.2",
            "1.0.0-9007199254740993.1",
            false,
        ),
        ("1.0.0-9007199254740991", "1.0.0-9007199254740992", true),
        ("1.0.0-9007199254740992", "1.0.0-9007199254740991", false),
        ("1.0.0-2", "1.0.0-10", true),
        ("1.0.0-alpha", "1.0.0-1", false),
        ("1.0.0-1", "1.0.0-alpha", true),
        ("1.0.0-a.1", "1.0.0-a", false),
        ("1.0.0-a", "1.0.0-a.1", true),
        (
            "1.0.0-99999999999999999999",
            "1.0.0-100000000000000000000",
            false,
        ),
        ("1.0.0-B", "1.0.0-a", true),
        ("1.0.0-rc.1", "1.0.0", true),
        ("1.0.0", "1.0.0-rc.1", false),
        (
            "1.0.0-x.9007199254740993",
            "1.0.0-x.9007199254740992.1",
            false,
        ),
    ] {
        assert_eq!(super::semver_lt(a, b), lt, "{a} < {b}");
    }
    // An installed newer prerelease past u64 is not replaced.
    let bundle = DaemonBundle {
        source: "x".into(),
        version: "1.0.0-1".into(),
        protocol: 3,
        node: ">=22".into(),
        digest: "d".into(),
    };
    for (version, protocol) in [
        ("1.0.0-18446744073709551616", json!(3)),
        ("0.9.0", json!(9007199254740992u64)),
    ] {
        let mut uploads = 0;
        let mut run = |_: &str, input: Option<&str>| -> Result<CommandResult, String> {
            uploads += usize::from(input.is_some());
            Ok(CommandResult {
                exit_code: Some(0),
                stdout: json!({ "status": "existing", "daemonPath": "/d", "nodeVersion": "24.0.0", "version": version, "protocol": protocol, "digest": "old" }).to_string(),
                stderr: String::new(),
            })
        };
        let error = bootstrap_daemon(&mut run, "h", "node", None, &bundle, &|| None).unwrap_err();
        assert_eq!(uploads, 0, "{version}");
        assert_ne!(error.code, "", "{version}");
    }
}

// `expandHomePath` joins with `path.join` (recorded with Node 24.22.3 `path.posix.join(home, rest)`).
#[cfg(unix)]
#[test]
fn home_paths_join_like_node() {
    let cases = [
        ("/home/u", ".ssh/cfg", "/home/u/.ssh/cfg"),
        ("/home/u", "a/../b", "/home/u/b"),
        ("/home/u", "./x/", "/home/u/x/"),
        ("/home/u", "../up", "/home/up"),
        ("/home/u", "", "/home/u"),
        ("/home/u", "a//b/", "/home/u/a/b/"),
        ("/home/u", "..", "/home"),
        ("/home/u", "../../..", "/"),
        ("/home/u/", ".ssh/cfg", "/home/u/.ssh/cfg"),
        ("/home/u/", "a/../b", "/home/u/b"),
        ("/home/u/", "./x/", "/home/u/x/"),
        ("/home/u/", "../up", "/home/up"),
        ("/home/u/", "", "/home/u/"),
        ("/home/u/", "a//b/", "/home/u/a/b/"),
        ("/home/u/", "..", "/home"),
        ("/home/u/", "../../..", "/"),
        ("/", ".ssh/cfg", "/.ssh/cfg"),
        ("/", "a/../b", "/b"),
        ("/", "./x/", "/x/"),
        ("/", "../up", "/up"),
        ("/", "", "/"),
        ("/", "a//b/", "/a/b/"),
        ("/", "..", "/"),
        ("/", "../../..", "/"),
        ("rel/h", ".ssh/cfg", "rel/h/.ssh/cfg"),
        ("rel/h", "a/../b", "rel/h/b"),
        ("rel/h", "./x/", "rel/h/x/"),
        ("rel/h", "../up", "rel/up"),
        ("rel/h", "", "rel/h"),
        ("rel/h", "a//b/", "rel/h/a/b/"),
        ("rel/h", "..", "rel"),
        ("rel/h", "../../..", ".."),
    ];
    for (home, rest, joined) in cases {
        assert_eq!(
            expand_home_path(&format!("~/{rest}"), home),
            joined,
            "{home} {rest}"
        );
    }
    assert_eq!(expand_home_path("~", "/home/u/"), "/home/u/");
    assert_eq!(expand_home_path("~user/x", "/home/u"), "~user/x");
}
