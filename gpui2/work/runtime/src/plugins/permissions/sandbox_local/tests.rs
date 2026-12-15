//! Ports of packages/sandbox/sandbox-local/tests/local.spec.ts and
//! acl-grants.spec.ts, and of
//! packages/sandbox/sandbox-windows-acl/tests/provider-chain.spec.ts. As in
//! the original, no real runner is assumed: probes, fake launchers and the
//! ACL grant surface are injected, and every case goes through the real
//! `confine` path.
use super::profiles::*;
use crate::plugins::permissions::sandbox::SANDBOX_UNAVAILABLE;
use super::*;
use crate::plugin_host::{Root, RootFacts};
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};

const WORKSPACE_SID: &str = "S-1-4-42-42";

fn root() -> Context {
    Root::new(RootFacts {
        home: std::env::temp_dir(),
        cwd: "/process/cwd".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

fn policy(mode: SandboxMode, root: &str) -> SandboxExecutionPolicy {
    SandboxExecutionPolicy {
        mode,
        workspace_root: root.into(),
        additional_writable_roots: None,
        session_id: None,
    }
}

fn ro() -> SandboxExecutionPolicy {
    policy(SandboxMode::ReadOnly, "/ws")
}

fn ww() -> SandboxExecutionPolicy {
    policy(SandboxMode::WorkspaceWrite, "/ws")
}

fn sv(items: &[&str]) -> Vec<String> {
    strings(items)
}

fn provider(config: Value, internals: SandboxInternals) -> LocalSandboxProvider {
    let provider = LocalSandboxProvider::new(&root(), &config).unwrap();
    *provider.internals.lock().unwrap() = internals;
    provider
}

fn confine(provider: &LocalSandboxProvider, argv: &[&str], policy: &SandboxExecutionPolicy) -> Result<ConfinedArgv, SandboxError> {
    provider.confine_now(&sv(argv), policy, None)
}

fn scratch(prefix: &str) -> String {
    let dir = tempfile::Builder::new().prefix(prefix).tempdir_in(tmpdir()).unwrap().keep();
    dunce::canonicalize(dir).unwrap().to_string_lossy().into_owned()
}

/// A counting probe returning `verdict`.
fn probe(verdict: bool) -> (Probe, Arc<AtomicUsize>) {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    (
        Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
            verdict
        }),
        calls,
    )
}

#[cfg(unix)]
fn script(prefix: &str, body: &str) -> String {
    use std::os::unix::fs::PermissionsExt;
    let dir = scratch(prefix);
    let path = format!("{dir}/{}", if prefix.contains("seatbelt") { "sandbox-exec" } else { LAUNCHER_BIN });
    std::fs::write(&path, format!("#!/bin/sh\n{body}")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[cfg(unix)]
fn fake_launcher(report: &str) -> String {
    script(
        "dsh-fake-landlock-",
        &format!("if [ \"$1\" = \"--probe\" ]; then echo \"{report}\"; exit 0; fi\nexit {LAUNCHER_FAILURE_EXIT}\n"),
    )
}

const SEATBELT_RO_PROFILE: &str =
    "(version 1) (allow default) (deny file-write*) (allow file-write* (literal \"/dev/null\"))";

fn bwrap_rule() -> Vec<RunnerFailureRule> {
    vec![RunnerFailureRule { fatal_signatures: sv(&["bwrap: "]), ..Default::default() }]
}

fn acl_rule() -> Vec<RunnerFailureRule> {
    vec![RunnerFailureRule {
        allowed_exit_codes: Some(vec![127]),
        fatal_signatures: sv(&["windows-acl-run: "]),
        informational_lines: None,
    }]
}

// ------------------------------------------------------- profile dialects

#[test]
fn bwrap_and_landlock_profiles_match_the_original() {
    assert_eq!(
        bwrap_profile_args(&ro()).unwrap(),
        sv(&["--ro-bind", "/", "/", "--dev", "/dev", "--unshare-pid", "--proc", "/proc", "--die-with-parent"])
    );
    assert_eq!(
        bwrap_profile_args(&ww()).unwrap(),
        sv(&["--ro-bind", "/", "/", "--dev", "/dev", "--unshare-pid", "--proc", "/proc", "--die-with-parent", "--tmpfs", "/tmp", "--bind", "/ws", "/ws"])
    );
    assert_eq!(landlock_profile_args(&ro()).unwrap(), sv(&["--ro", "/", "--rw", "/dev/null"]));
    assert_eq!(
        landlock_profile_args(&ww()).unwrap(),
        sv(&["--ro", "/", "--rw", "/dev/null", "--rw", "/tmp", "--rw", "/ws"])
    );
}

/// An SBPL string body: a Windows path's `\` separators are escaped (a POSIX
/// path is unchanged).
fn sbpl_escaped(path: &str) -> String {
    path.replace('\\', "\\\\").replace('"', "\\\"")
}

#[test]
fn workspace_write_profiles_add_each_explicit_extra_root() {
    let ws = scratch("dsh-ws-");
    let extra = scratch("dsh-extra-");
    let policy = SandboxExecutionPolicy {
        additional_writable_roots: Some(vec![extra.clone()]),
        ..policy(SandboxMode::WorkspaceWrite, &ws)
    };
    let mut expected = sv(&["--ro-bind", "/", "/", "--dev", "/dev", "--unshare-pid", "--proc", "/proc", "--die-with-parent", "--tmpfs", "/tmp"]);
    expected.extend([ "--bind".into(), ws.clone(), ws.clone(), "--bind".into(), extra.clone(), extra.clone()]);
    assert_eq!(bwrap_profile_args(&policy).unwrap(), expected);
    assert_eq!(
        landlock_profile_args(&policy).unwrap(),
        sv(&["--ro", "/", "--rw", "/dev/null", "--rw", "/tmp", "--rw", &ws, "--rw", &extra])
    );
    assert!(seatbelt_profile_args(&policy).unwrap()[1].contains(&format!("(subpath \"{}\")", sbpl_escaped(&extra))));
}

#[test]
fn read_only_ignores_extra_roots_in_every_dialect() {
    let policy = SandboxExecutionPolicy {
        additional_writable_roots: Some(vec!["/extra".into()]),
        ..ro()
    };
    assert!(!bwrap_profile_args(&policy).unwrap().contains(&"--bind".to_owned()));
    assert_eq!(landlock_profile_args(&policy).unwrap(), sv(&["--ro", "/", "--rw", "/dev/null"]));
    assert_eq!(seatbelt_profile_args(&policy).unwrap(), sv(&["-p", SEATBELT_RO_PROFILE]));
    assert_eq!(seatbelt_profile_args(&ro()).unwrap(), sv(&["-p", SEATBELT_RO_PROFILE]));
}

#[test]
fn seatbelt_workspace_write_grants_the_workspace_tmp_and_the_user_temp_dir() {
    let mut roots = vec!["/ws".to_owned()];
    for path in ["/tmp".to_owned(), tmpdir()] {
        let real = canonical_path(&path);
        if !roots.contains(&real) {
            roots.push(real);
        }
    }
    let allow = format!(
        "(allow file-write* {})",
        roots.iter().map(|root| format!("(subpath \"{}\")", sbpl_escaped(root))).collect::<Vec<_>>().join(" ")
    );
    assert_eq!(seatbelt_profile_args(&ww()).unwrap(), sv(&["-p", &format!("{SEATBELT_RO_PROFILE} {allow}")]));
    // A workspace that already IS the temp dir is granted once.
    let profile = seatbelt_profile_args(&policy(SandboxMode::WorkspaceWrite, &tmpdir())).unwrap()[1].clone();
    let grant = format!("(subpath \"{}\")", sbpl_escaped(&canonical_path(&tmpdir())));
    assert_eq!(profile.matches(&grant).count(), 1);
}

#[test]
fn sbpl_strings_escape_backslashes_and_quotes() {
    assert_eq!(sbpl_string(r#"/a\b"c"#), r#""/a\\b\"c""#);
}

// ------------------------------------------------------ runnerCommand config

#[test]
fn a_runner_command_skips_the_chain_and_asserts_full_enforcement() {
    let (probe_bwrap, bwrap_calls) = probe(false);
    let sandbox = provider(
        json!({"runnerCommand": ["fake-runner", "--flag"], "runnerFailureSignatures": ["fake-runner: profile rejected"]}),
        SandboxInternals { probe_bwrap: Some(probe_bwrap), ..Default::default() },
    );
    let confined = confine(&sandbox, &["bash", "-c", "echo hi"], &ww()).unwrap();
    let mut argv = sv(&["fake-runner", "--flag"]);
    argv.extend(bwrap_profile_args(&ww()).unwrap());
    argv.extend(sv(&["--", "bash", "-c", "echo hi"]));
    assert_eq!(
        confined,
        ConfinedArgv {
            argv,
            enforcement: SandboxEnforcement::Full,
            denial_signatures: sv(&["read-only file system", "permission denied"]),
            runner_failure_rules: vec![RunnerFailureRule {
                fatal_signatures: sv(&["fake-runner: profile rejected"]),
                ..Default::default()
            }],
        }
    );
    assert_eq!(bwrap_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn an_empty_runner_command_means_the_platform_chain_still_gates() {
    let (probe_bwrap, calls) = probe(false);
    let sandbox = provider(
        json!({"runnerCommand": []}),
        SandboxInternals {
            platform: Some("linux".into()),
            probe_bwrap: Some(probe_bwrap),
            probe_landlock: Some(Arc::new(|_| None)),
            ..Default::default()
        },
    );
    assert_eq!(confine(&sandbox, &["true"], &ro()).unwrap_err().code, SANDBOX_UNAVAILABLE);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn runner_configuration_is_validated_like_the_original() {
    let error = |config: Value| LocalSandboxProvider::new(&root(), &config).err().unwrap();
    assert!(error(json!({"runnerCommand": ["fake-runner"]})).contains("runnerCommand requires at least one runnerFailureSignatures entry"));
    assert!(error(json!({"runnerFailureSignatures": ["profile rejected"]})).contains("runnerFailureSignatures requires runnerCommand"));
    for signature in ["  ", "fatal\ncontinued", "fatal\rcontinued"] {
        assert!(error(json!({"runnerCommand": ["fake-runner"], "runnerFailureSignatures": [signature]}))
            .contains("runnerFailureSignatures entries must be non-empty single-line strings"));
    }
    assert!(error(json!({"probeTimeoutMs": 0})).contains("probeTimeoutMs must be a positive finite number"));
}

// ------------------------------------------------------------ the chains

#[test]
fn linux_probes_bwrap_first_and_caches_the_verdict() {
    let (probe_bwrap, bwrap_calls) = probe(true);
    let landlock_calls = Arc::new(AtomicUsize::new(0));
    let counter = landlock_calls.clone();
    let sandbox = provider(
        json!({}),
        SandboxInternals {
            platform: Some("linux".into()),
            probe_bwrap: Some(probe_bwrap),
            probe_landlock: Some(Arc::new(move |_| {
                counter.fetch_add(1, Ordering::SeqCst);
                Some(SandboxEnforcement::Full)
            })),
            ..Default::default()
        },
    );
    let mut argv = vec!["bwrap".to_owned()];
    argv.extend(bwrap_profile_args(&ro()).unwrap());
    argv.extend(sv(&["--", "true"]));
    assert_eq!(
        confine(&sandbox, &["true"], &ro()).unwrap(),
        ConfinedArgv {
            argv,
            enforcement: SandboxEnforcement::Full,
            denial_signatures: sv(&["read-only file system"]),
            runner_failure_rules: bwrap_rule(),
        }
    );
    confine(&sandbox, &["true"], &ww()).unwrap();
    assert_eq!(bwrap_calls.load(Ordering::SeqCst), 1);
    assert_eq!(landlock_calls.load(Ordering::SeqCst), 0);
}

#[test]
fn linux_falls_back_to_the_landlock_launcher() {
    let (probe_bwrap, _) = probe(false);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let record = seen.clone();
    let sandbox = provider(
        json!({}),
        SandboxInternals {
            platform: Some("linux".into()),
            probe_bwrap: Some(probe_bwrap),
            probe_landlock: Some(Arc::new(move |launcher| {
                record.lock().unwrap().push(launcher.to_owned());
                Some(SandboxEnforcement::Full)
            })),
            landlock_launcher: Some("/opt/landlock-run".into()),
            ..Default::default()
        },
    );
    let mut argv = vec!["/opt/landlock-run".to_owned()];
    argv.extend(landlock_profile_args(&ww()).unwrap());
    argv.extend(sv(&["--", "bash", "-c", "echo hi"]));
    assert_eq!(
        confine(&sandbox, &["bash", "-c", "echo hi"], &ww()).unwrap(),
        ConfinedArgv {
            argv,
            enforcement: SandboxEnforcement::Full,
            denial_signatures: sv(&["permission denied"]),
            runner_failure_rules: vec![RunnerFailureRule {
                allowed_exit_codes: Some(vec![125]),
                fatal_signatures: sv(&["landlock-run: "]),
                informational_lines: Some(sv(&["landlock-run: partial enforcement (older Landlock ABI)"])),
            }],
        }
    );
    assert_eq!(*seen.lock().unwrap(), sv(&["/opt/landlock-run"]));
}

#[test]
fn darwin_selects_seatbelt_without_probing() {
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let sandbox = provider(
        json!({}),
        SandboxInternals {
            platform: Some("darwin".into()),
            probe_seatbelt: Some(Arc::new(move |_| {
                counter.fetch_add(1, Ordering::SeqCst);
                true
            })),
            ..Default::default()
        },
    );
    let mut argv = vec!["sandbox-exec".to_owned()];
    argv.extend(seatbelt_profile_args(&ro()).unwrap());
    argv.extend(sv(&["--", "bash", "-c", "echo hi"]));
    assert_eq!(
        confine(&sandbox, &["bash", "-c", "echo hi"], &ro()).unwrap(),
        ConfinedArgv {
            argv,
            enforcement: SandboxEnforcement::Full,
            denial_signatures: sv(&["operation not permitted"]),
            runner_failure_rules: vec![RunnerFailureRule { fatal_signatures: sv(&["sandbox-exec: "]), ..Default::default() }],
        }
    );
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}

#[test]
fn a_platform_with_no_chain_fails_closed_without_probing_and_caches_it() {
    let (probe_bwrap, calls) = probe(true);
    let sandbox = provider(
        json!({}),
        SandboxInternals { platform: Some("freebsd".into()), probe_bwrap: Some(probe_bwrap), ..Default::default() },
    );
    let error = confine(&sandbox, &["true"], &ro()).unwrap_err();
    assert_eq!((error.name, error.code), ("SandboxUnavailableError", SANDBOX_UNAVAILABLE));
    assert_eq!(calls.load(Ordering::SeqCst), 0);

    let (probe_bwrap, calls) = probe(false);
    let sandbox = provider(
        json!({}),
        SandboxInternals {
            platform: Some("linux".into()),
            probe_bwrap: Some(probe_bwrap),
            probe_landlock: Some(Arc::new(|_| None)),
            ..Default::default()
        },
    );
    assert_eq!(confine(&sandbox, &["true"], &ro()).unwrap_err().code, SANDBOX_UNAVAILABLE);
    assert_eq!(confine(&sandbox, &["true"], &ro()).unwrap_err().code, SANDBOX_UNAVAILABLE);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[test]
fn the_real_default_probes_are_usable_here_or_fail_closed() {
    for platform in [Some("linux".to_owned()), None] {
        let sandbox = provider(json!({}), SandboxInternals { platform, ..Default::default() });
        if let Err(error) = confine(&sandbox, &["true"], &ro()) {
            assert_eq!(error.code, SANDBOX_UNAVAILABLE);
        }
    }
}

#[cfg(unix)]
#[test]
fn the_default_landlock_probe_reads_the_launcher_report() {
    let linux = |launcher: String, timeout: u64| {
        provider(
            json!({"probeTimeoutMs": timeout}),
            SandboxInternals {
                platform: Some("linux".into()),
                probe_bwrap: Some(Arc::new(|| false)),
                landlock_launcher: Some(launcher),
                ..Default::default()
            },
        )
    };
    let full = linux(fake_launcher("landlock: fully enforced"), 5_000);
    assert_eq!(confine(&full, &["true"], &ro()).unwrap().enforcement, SandboxEnforcement::Full);
    let partial = linux(fake_launcher("landlock: partially enforced (older ABI)"), 5_000);
    assert_eq!(confine(&partial, &["true"], &ro()).unwrap().enforcement, SandboxEnforcement::Partial);
    let failing = linux(script("dsh-fake-landlock-", &format!("exit {LAUNCHER_FAILURE_EXIT}\n")), 5_000);
    assert_eq!(confine(&failing, &["true"], &ro()).unwrap_err().code, SANDBOX_UNAVAILABLE);
    // The probe bound reaches the spawn: a 1s launcher is usable under a
    // patient budget and unusable under 250ms.
    let slow = script("dsh-slow-landlock-", "sleep 1\necho \"landlock: fully enforced\"\nexit 0\n");
    assert_eq!(confine(&linux(slow.clone(), 15_000), &["true"], &ro()).unwrap().enforcement, SandboxEnforcement::Full);
    assert_eq!(confine(&linux(slow, 250), &["true"], &ro()).unwrap_err().code, SANDBOX_UNAVAILABLE);
}

#[test]
fn without_a_packaged_launcher_the_landlock_rung_is_unusable() {
    // launcherPath() of an install without the platform package: the
    // rung probes unusable. The original has no config or environment
    // override; a `landlockLauncher` config value changes nothing.
    std::env::set_var("DSH_LANDLOCK_RUN", "/bin/true");
    let sandbox = LocalSandboxProvider::new(&root(), &json!({"landlockLauncher": "/bin/true"})).unwrap();
    std::env::remove_var("DSH_LANDLOCK_RUN");
    assert_ne!(sandbox.landlock_launcher.as_deref(), Some("/bin/true"));
    if sandbox.landlock_launcher.is_none() {
        *sandbox.internals.lock().unwrap() = SandboxInternals {
            platform: Some("linux".into()),
            probe_bwrap: Some(Arc::new(|| false)),
            ..Default::default()
        };
        assert_eq!(confine(&sandbox, &["true"], &ro()).unwrap_err().code, SANDBOX_UNAVAILABLE);
    }
}

#[cfg(unix)]
#[test]
fn the_default_seatbelt_probe_runs_the_executable() {
    let chain = |status: i32| {
        let exec = script("dsh-fake-seatbelt-", &format!("exit {status}\n"));
        let sandbox = provider(
            json!({}),
            SandboxInternals {
                chain: Some(vec![Runner::Bwrap, Runner::Seatbelt]),
                probe_bwrap: Some(Arc::new(|| false)),
                seatbelt_exec: Some(exec.clone()),
                ..Default::default()
            },
        );
        (sandbox, exec)
    };
    let (sandbox, exec) = chain(0);
    let mut argv = vec![exec];
    argv.extend(seatbelt_profile_args(&ro()).unwrap());
    argv.extend(sv(&["--", "true"]));
    let confined = confine(&sandbox, &["true"], &ro()).unwrap();
    assert_eq!((confined.argv, confined.enforcement), (argv, SandboxEnforcement::Full));
    assert_eq!(confine(&chain(1).0, &["true"], &ro()).unwrap_err().code, SANDBOX_UNAVAILABLE);
}

// ------------------------------------------------------- windows-acl chain

fn acl_args() -> Option<Vec<String>> {
    Some(sv(&["node", "windows-acl-runner.js"]))
}

#[test]
fn the_win32_chain_wraps_agentless_calls_with_the_temp_root_and_no_sids() {
    let (probe_acl, calls) = probe(true);
    let sandbox = provider(
        json!({}),
        SandboxInternals {
            platform: Some("win32".into()),
            windows_acl_runner_args: acl_args(),
            probe_windows_acl: Some(probe_acl),
            ..Default::default()
        },
    );
    let confined = confine(&sandbox, &["pwsh", "/Command", "x"], &ww()).unwrap();
    assert_eq!(
        confined.argv,
        sv(&["node", "windows-acl-runner.js", "--workspace", "/ws", "--temp", &tmpdir(), "--mode", "workspace-write", "--", "pwsh", "/Command", "x"])
    );
    assert_eq!(confined.enforcement, SandboxEnforcement::Partial);
    assert_eq!(
        confined.denial_signatures,
        sv(&["access is denied", "access to the path", "permission denied", "operation not permitted"])
    );
    assert_eq!(confined.runner_failure_rules, acl_rule());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    let read_only = confine(&sandbox, &["true"], &ro()).unwrap();
    assert_eq!(read_only.argv[read_only.argv.len() - 4..], sv(&["--mode", "read-only", "--", "true"]));
}

#[test]
fn the_acl_probe_arbitrates_a_grown_chain() {
    let (probe_acl, calls) = probe(true);
    let sandbox = provider(
        json!({}),
        SandboxInternals {
            chain: Some(vec![Runner::WindowsAcl, Runner::Bwrap]),
            probe_windows_acl: Some(probe_acl),
            probe_bwrap: Some(Arc::new(|| false)),
            windows_acl_runner_args: acl_args(),
            ..Default::default()
        },
    );
    let confined = confine(&sandbox, &["true"], &ro()).unwrap();
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(confined.enforcement, SandboxEnforcement::Partial);
    assert_eq!(confined.runner_failure_rules, acl_rule());

    let (probe_acl, calls) = probe(false);
    let sandbox = provider(
        json!({}),
        SandboxInternals {
            chain: Some(vec![Runner::WindowsAcl, Runner::Bwrap]),
            probe_windows_acl: Some(probe_acl),
            probe_bwrap: Some(Arc::new(|| true)),
            ..Default::default()
        },
    );
    assert_eq!(confine(&sandbox, &["true"], &ro()).unwrap().argv[0], "bwrap");
    assert_eq!(calls.load(Ordering::SeqCst), 1);

    // An empty runner invocation reads as unusable (the probe's empty-argv guard).
    let sandbox = provider(
        json!({}),
        SandboxInternals {
            chain: Some(vec![Runner::WindowsAcl, Runner::Bwrap]),
            probe_bwrap: Some(Arc::new(|| true)),
            windows_acl_runner_args: Some(Vec::new()),
            ..Default::default()
        },
    );
    assert_eq!(confine(&sandbox, &["true"], &ro()).unwrap().argv[0], "bwrap");
}

#[test]
fn the_acl_rung_ignores_extra_directory_grants() {
    let extra = scratch("dsh-extra-acl-");
    let file = format!("{extra}/file.txt");
    std::fs::write(&file, "file").unwrap();
    for base in [ro(), ww()] {
        let sandbox = provider(
            json!({}),
            SandboxInternals {
                chain: Some(vec![Runner::WindowsAcl]),
                windows_acl_runner_args: acl_args(),
                ..Default::default()
            },
        );
        let original = confine(&sandbox, &["true"], &base).unwrap();
        let widened = SandboxExecutionPolicy {
            additional_writable_roots: Some(vec![extra.clone(), format!("{extra}/missing"), file.clone()]),
            ..base
        };
        assert_eq!(confine(&sandbox, &["true"], &widened).unwrap(), original);
    }
    let _ = std::fs::remove_dir_all(extra);
}

#[test]
fn the_runner_prefix_is_this_binary_in_its_hidden_runner_mode() {
    let sandbox = provider(json!({}), SandboxInternals { platform: Some("win32".into()), ..Default::default() });
    let confined = confine(&sandbox, &["true"], &ro()).unwrap();
    let exe = std::env::current_exe().unwrap().to_string_lossy().into_owned();
    assert_eq!(confined.argv[..2], [exe, windows_acl::runner::RUNNER_FLAG.to_owned()]);
}

// ------------------------------------------------------ windows-acl grants

#[derive(Default)]
struct GrantState {
    grants: Vec<Arc<Mutex<GrantRecord>>>,
    add_failure: Option<(Option<bool>, String)>,
    create_temp_failure: Option<String>,
    create_workspace_failure: Option<String>,
    dispose_failure: Option<String>,
}

#[derive(Debug, Default)]
struct GrantRecord {
    write_sid: String,
    added: Vec<(String, bool)>,
    disposed: bool,
}

struct FakeGrant {
    record: Arc<Mutex<GrantRecord>>,
    state: Arc<Mutex<GrantState>>,
}

impl WriteGrant for FakeGrant {
    fn add(&mut self, path: &str, standing: bool) -> Result<(), ErrorCause> {
        self.record.lock().unwrap().added.push((path.to_owned(), standing));
        match &self.state.lock().unwrap().add_failure {
            Some((only, message)) if only.is_none_or(|only| only == standing) => Err(ErrorCause::new("Error", message.clone())),
            _ => Ok(()),
        }
    }
    fn dispose(&mut self) -> Result<(), ErrorCause> {
        if let Some(message) = &self.state.lock().unwrap().dispose_failure {
            return Err(ErrorCause::new("Error", message.clone()));
        }
        self.record.lock().unwrap().disposed = true;
        Ok(())
    }
}

struct FakeAcl(Arc<Mutex<GrantState>>);

impl AclBackend for FakeAcl {
    fn create_grant(&self, write_sid: &str) -> Result<Box<dyn WriteGrant>, ErrorCause> {
        let mut state = self.0.lock().unwrap();
        let temp = write_sid.starts_with("TEMP:");
        let failure = if temp { &state.create_temp_failure } else { &state.create_workspace_failure };
        if let Some(message) = failure {
            return Err(ErrorCause::new("Error", message.clone()));
        }
        let record = Arc::new(Mutex::new(GrantRecord { write_sid: write_sid.into(), ..Default::default() }));
        state.grants.push(record.clone());
        Ok(Box::new(FakeGrant { record, state: self.0.clone() }))
    }
    fn workspace_write_sid(&self, _workspace_root: &str) -> String {
        WORKSPACE_SID.into()
    }
    fn temp_write_sid(&self, temp_dir: &str) -> String {
        format!("TEMP:{temp_dir}")
    }
    fn is_temp_root_inside_workspace(&self, workspace_root: &str, temp_root: &str) -> Result<bool, ErrorCause> {
        let real = |path: &str| {
            dunce::canonicalize(path)
                .map(|path| path.to_string_lossy().into_owned())
                .map_err(|error| io_cause(&error, "realpath", path))
        };
        let (workspace, temp) = (real(workspace_root)?, real(temp_root)?);
        Ok(temp == workspace || temp.starts_with(&format!("{workspace}{}", std::path::MAIN_SEPARATOR)))
    }
}

struct AclSetup {
    sandbox: LocalSandboxProvider,
    state: Arc<Mutex<GrantState>>,
}

fn acl_setup() -> AclSetup {
    let state = Arc::new(Mutex::new(GrantState::default()));
    let sandbox = provider(
        json!({}),
        SandboxInternals {
            platform: Some("win32".into()),
            windows_acl_runner_args: acl_args(),
            acl: Some(Arc::new(FakeAcl(state.clone()))),
            ..Default::default()
        },
    );
    AclSetup { sandbox, state }
}

fn session(mode: SandboxMode, root: &str, id: &str) -> SandboxExecutionPolicy {
    SandboxExecutionPolicy { session_id: Some(id.into()), ..policy(mode, root) }
}

fn flag(argv: &[String], name: &str) -> Option<String> {
    argv.iter().position(|arg| arg == name).and_then(|index| argv.get(index + 1).cloned())
}

impl AclSetup {
    fn grants(&self) -> Vec<(String, Vec<(String, bool)>, bool)> {
        self.state
            .lock()
            .unwrap()
            .grants
            .iter()
            .map(|grant| {
                let grant = grant.lock().unwrap();
                (grant.write_sid.clone(), grant.added.clone(), grant.disposed)
            })
            .collect()
    }
    fn set(&self, change: impl FnOnce(&mut GrantState)) {
        change(&mut self.state.lock().unwrap());
    }
}

#[test]
fn a_cancelled_request_creates_no_grants() {
    let setup = acl_setup();
    let ws = scratch("dsh-acl-grants-ws-");
    let (sender, signal) = tokio::sync::watch::channel(true);
    let error = setup
        .sandbox
        .confine_now(&sv(&["true"]), &session(SandboxMode::WorkspaceWrite, &ws, "cancelled"), Some(&signal))
        .unwrap_err();
    drop(sender);
    assert_eq!(error.name, "AbortError");
    assert!(setup.grants().is_empty());
}

#[test]
fn workspace_write_materializes_one_standing_and_one_temp_grant_then_reuses_both() {
    let setup = acl_setup();
    let ws = scratch("dsh-acl-grants-ws-");
    let policy = session(SandboxMode::WorkspaceWrite, &ws, "sess-1");
    let confined = confine(&setup.sandbox, &["pwsh", "/Command", "x"], &policy).unwrap();
    let temp = flag(&confined.argv, "--temp").unwrap();
    let temp_sid = flag(&confined.argv, "--temp-write-sid").unwrap();
    let name = std::path::Path::new(&temp).file_name().unwrap().to_string_lossy().into_owned();
    assert!(name.starts_with("dsh-") && name.len() == 10, "{name}");
    assert_eq!(temp_sid, format!("TEMP:{temp}"));
    assert_eq!(
        confined.argv,
        sv(&["node", "windows-acl-runner.js", "--workspace", &ws, "--temp", &temp, "--mode", "workspace-write", "--write-sid", WORKSPACE_SID, "--temp-write-sid", &temp_sid, "--", "pwsh", "/Command", "x"])
    );
    assert_eq!(
        setup.grants(),
        vec![
            (WORKSPACE_SID.to_owned(), vec![(ws.clone(), true)], false),
            (temp_sid.clone(), vec![(temp.clone(), false)], false),
        ]
    );
    assert!(std::path::Path::new(&temp).is_dir());

    let extra = scratch("dsh-acl-grants-ws-");
    let widened = SandboxExecutionPolicy { additional_writable_roots: Some(vec![extra.clone()]), ..policy };
    assert_eq!(confine(&setup.sandbox, &["pwsh", "/Command", "x"], &widened).unwrap().argv, confined.argv);
    assert_eq!(setup.grants().len(), 2);

    setup.sandbox.revoke_acl_grants();
    assert!(setup.grants().iter().all(|(_, _, disposed)| *disposed));
    assert!(!std::path::Path::new(&temp).exists());
    // Unload closes the provider: a late confine publishes no new grant.
    let late = confine(&setup.sandbox, &["pwsh", "/Command", "x"], &session(SandboxMode::WorkspaceWrite, &ws, "sess-late"));
    assert_eq!(late.unwrap_err().code, SANDBOX_UNAVAILABLE);
    assert_eq!(setup.grants().len(), 2);
    for dir in [ws, extra] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn read_only_materializes_nothing_and_a_downgrade_keeps_grants_reusable() {
    let setup = acl_setup();
    let ws = scratch("dsh-acl-grants-ws-");
    let read_only = session(SandboxMode::ReadOnly, &ws, "switch");
    let workspace_write = session(SandboxMode::WorkspaceWrite, &ws, "switch");
    assert_eq!(
        confine(&setup.sandbox, &["true"], &read_only).unwrap().argv,
        sv(&["node", "windows-acl-runner.js", "--workspace", &ws, "--temp", &tmpdir(), "--mode", "read-only", "--", "true"])
    );
    assert!(setup.grants().is_empty());
    let upgraded = confine(&setup.sandbox, &["true"], &workspace_write).unwrap();
    assert_ne!(flag(&upgraded.argv, "--temp-write-sid").as_deref(), Some(WORKSPACE_SID));
    assert_eq!(setup.grants().len(), 2);
    confine(&setup.sandbox, &["true"], &read_only).unwrap();
    assert_eq!(setup.grants().len(), 2);
    assert!(setup.grants().iter().all(|(_, _, disposed)| !disposed));
    assert_eq!(confine(&setup.sandbox, &["true"], &workspace_write).unwrap().argv, upgraded.argv);
    setup.sandbox.revoke_acl_grants();
    let _ = std::fs::remove_dir_all(ws);
}

#[test]
fn a_fresh_provider_gives_a_resumed_session_a_new_temp_path_and_sid() {
    let ws = scratch("dsh-acl-grants-ws-");
    let policy = session(SandboxMode::WorkspaceWrite, &ws, "resumed");
    let first = acl_setup();
    let first_argv = confine(&first.sandbox, &["true"], &policy).unwrap().argv;
    let second = acl_setup();
    let second_argv = confine(&second.sandbox, &["true"], &policy).unwrap().argv;
    let (first_temp, second_temp) = (flag(&first_argv, "--temp").unwrap(), flag(&second_argv, "--temp").unwrap());
    assert_ne!(first_temp, second_temp);
    assert_ne!(flag(&first_argv, "--temp-write-sid"), flag(&second_argv, "--temp-write-sid"));
    assert!(std::path::Path::new(&first_temp).is_dir() && std::path::Path::new(&second_temp).is_dir());
    second.sandbox.revoke_acl_grants();
    first.sandbox.revoke_acl_grants();
    let _ = std::fs::remove_dir_all(ws);
}

#[test]
fn forks_and_workspace_moves_get_distinct_temp_capabilities() {
    let setup = acl_setup();
    let (ws_a, ws_b) = (scratch("dsh-acl-grants-ws-"), scratch("dsh-acl-grants-ws-"));
    let parent = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws_a, "parent")).unwrap().argv;
    let child = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws_a, "child")).unwrap().argv;
    let moved = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws_b, "parent")).unwrap().argv;
    assert_ne!(flag(&child, "--temp"), flag(&parent, "--temp"));
    assert_ne!(flag(&child, "--temp-write-sid"), flag(&parent, "--temp-write-sid"));
    assert_ne!(flag(&moved, "--temp"), flag(&parent, "--temp"));
    assert_eq!(setup.grants().len(), 5);
    setup.sandbox.revoke_acl_grants();
    for dir in [ws_a, ws_b] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn a_workspace_grant_failure_disposes_its_sid_and_aggregates_cleanup() {
    let setup = acl_setup();
    let ws = scratch("dsh-acl-grants-ws-");
    setup.set(|state| state.add_failure = Some((Some(true), "workspace grant exploded".into())));
    let error = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws, "workspace-fail")).unwrap_err();
    assert_eq!((error.name, error.code), ("SandboxPreparationError", "SANDBOX_PREPARATION_FAILED"));
    assert!(error.message.contains("workspace grant failed: Error: workspace grant exploded"), "{}", error.message);
    assert_eq!(error.cause.as_deref().map(|cause| cause.message.as_str()), Some("workspace grant exploded"));
    assert_eq!(setup.grants().len(), 1);
    assert!(setup.grants()[0].2);

    setup.set(|state| state.dispose_failure = Some("workspace cleanup exploded".into()));
    let error = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws, "workspace-cleanup-fail")).unwrap_err();
    assert!(error.message.contains("workspace grant failed and its cleanup also failed"));
    let cause = error.cause.unwrap();
    assert_eq!(cause.name, "AggregateError");
    assert_eq!(
        cause.errors.iter().map(|error| error.message.as_str()).collect::<Vec<_>>(),
        ["workspace grant exploded", "workspace cleanup exploded"]
    );
    assert_eq!(setup.grants().len(), 2);
    let _ = std::fs::remove_dir_all(ws);
}

#[test]
fn sid_and_resolution_failures_are_coded_before_any_grant() {
    let setup = acl_setup();
    let ws = scratch("dsh-acl-grants-ws-");
    setup.set(|state| state.create_workspace_failure = Some("ConvertStringSidToSidW failed (Win32 1337)".into()));
    let error = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws, "sid-fail")).unwrap_err();
    assert_eq!((error.name, error.code), ("SandboxPreparationError", "SANDBOX_PREPARATION_FAILED"));
    assert_eq!(error.cause.unwrap().message, "ConvertStringSidToSidW failed (Win32 1337)");
    let missing = format!("{ws}/missing");
    let error = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &missing, "missing")).unwrap_err();
    assert_eq!(error.code, "SANDBOX_PREPARATION_FAILED");
    assert!(error.message.contains("workspace and temp directory resolution failed"));
    let cause = error.cause.unwrap();
    assert_eq!(cause.code.as_deref(), Some("ENOENT"));
    assert_eq!((cause.syscall.as_deref(), cause.path.as_deref()), (Some("realpath"), Some(missing.as_str())));
    assert!(setup.grants().is_empty());
    let _ = std::fs::remove_dir_all(ws);
}

#[test]
fn a_workspace_containing_the_temp_root_is_refused_before_any_grant() {
    let setup = acl_setup();
    let temp = canonical_path(&tmpdir());
    let error = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &temp, "overlap")).unwrap_err();
    assert_eq!((error.name, error.code), ("SandboxPreparationError", "SANDBOX_INVALID_TEMP_ROOT"));
    assert!(error.message.contains("temp root must be outside the workspace"));
    assert!(setup.grants().is_empty());
}

#[test]
fn temp_grant_failures_remove_the_random_directory_and_aggregate_cleanup() {
    let setup = acl_setup();
    let ws = scratch("dsh-acl-grants-ws-");
    setup.set(|state| state.create_temp_failure = Some("temp SID creation exploded".into()));
    let error = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws, "create-fail")).unwrap_err();
    assert_eq!(error.code, "SANDBOX_PREPARATION_FAILED");
    assert_eq!(error.cause.unwrap().message, "temp SID creation exploded");
    assert_eq!(setup.grants().len(), 1);

    setup.set(|state| {
        state.create_temp_failure = None;
        state.add_failure = Some((Some(false), "temp add exploded".into()));
    });
    let error = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws, "add-fail")).unwrap_err();
    assert_eq!(error.cause.unwrap().message, "temp add exploded");
    let (_, added, disposed) = setup.grants().pop().unwrap();
    assert!(disposed);
    assert_eq!(added.len(), 1);
    assert!(!std::path::Path::new(&added[0].0).exists());

    setup.sandbox.internals.lock().unwrap().rm_temp_dir =
        Some(Arc::new(|_| Err(ErrorCause::new("Error", "temp rm exploded"))));
    let error = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws, "rm-fail")).unwrap_err();
    assert!(error.message.contains("temp grant materialization failed and its cleanup also failed"));
    let leaked = setup.grants().pop().unwrap().1[0].0.clone();
    setup.sandbox.internals.lock().unwrap().rm_temp_dir = None;
    let _ = std::fs::remove_dir_all(leaked);

    setup.set(|state| state.dispose_failure = Some("temp cleanup exploded".into()));
    let error = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws, "aggregate-fail")).unwrap_err();
    assert!(error.message.contains("temp grant materialization failed and its cleanup also failed"));
    let _ = std::fs::remove_dir_all(ws);
}

#[cfg(unix)]
#[test]
fn a_private_temp_directory_that_cannot_be_created_is_coded() {
    use std::os::unix::fs::PermissionsExt;
    if running_as_root() {
        return;
    }
    let setup = acl_setup();
    let ws = scratch("dsh-acl-grants-ws-");
    let locked = scratch("dsh-acl-locked-temp-");
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o500)).unwrap();
    // The original points TMPDIR at the locked directory; the hook does the
    // same without changing the environment of parallel tests.
    setup.sandbox.internals.lock().unwrap().temp_root = Some(locked.clone());
    let result = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws, "mkdtemp-fail"));
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o700)).unwrap();
    let error = result.unwrap_err();
    assert_eq!(error.code, "SANDBOX_PREPARATION_FAILED");
    assert!(error.message.contains("private temp directory creation failed"), "{}", error.message);
    assert_eq!(error.cause.unwrap().code.as_deref(), Some("EACCES"));
    for dir in [ws, locked] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[cfg(unix)]
fn running_as_root() -> bool {
    std::process::Command::new("id")
        .arg("-u")
        .output()
        .map(|output| String::from_utf8_lossy(&output.stdout).trim() == "0")
        .unwrap_or(false)
}

#[test]
fn provider_teardown_reports_cleanup_failures_without_aborting() {
    let setup = acl_setup();
    let ws = scratch("dsh-acl-grants-ws-");
    let argv = confine(&setup.sandbox, &["true"], &session(SandboxMode::WorkspaceWrite, &ws, "dispose")).unwrap().argv;
    let temp = flag(&argv, "--temp").unwrap();
    setup.set(|state| state.dispose_failure = Some("revoke exploded".into()));
    let removals = Arc::new(AtomicUsize::new(0));
    let counter = removals.clone();
    setup.sandbox.internals.lock().unwrap().rm_temp_dir = Some(Arc::new(move |_| {
        counter.fetch_add(1, Ordering::SeqCst);
        Err(ErrorCause::new("Error", "rm exploded"))
    }));
    // Three failures (two grants, one directory) are warned; nothing throws,
    // and the injected removal leaves the directory behind.
    setup.sandbox.revoke_acl_grants();
    assert_eq!(removals.load(Ordering::SeqCst), 1);
    assert!(std::path::Path::new(&temp).is_dir());
    // A second revoke has nothing left to do.
    setup.sandbox.revoke_acl_grants();
    assert_eq!(removals.load(Ordering::SeqCst), 1);
    for dir in [temp, ws] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[test]
fn an_acl_error_becomes_a_coded_cause() {
    let cause = acl_cause(&AclError::Win32 { api: "SetNamedSecurityInfoW".into(), code: 5, detail: None });
    assert_eq!(cause.code.as_deref(), Some("WIN32_ERROR"));
    assert_eq!(cause.message, "SetNamedSecurityInfoW failed (Win32 5)");
    // Win32Error's own fields survive as the cause's.
    assert_eq!((cause.api.as_deref(), cause.win32_code), (Some("SetNamedSecurityInfoW"), Some(5)));
}

// ------------------------------------------------------------ registration

#[tokio::test]
async fn the_plugin_provides_the_sandbox_service_and_revokes_on_unload() {
    let ctx = root();
    let fiber = ctx.plugin(plugin(), json!({}), Default::default()).unwrap();
    assert_eq!(fiber.state(), crate::plugin_host::FiberState::Active);
    assert!(ctx.get::<SandboxHandle>("sandbox").is_some());
    let provider = ctx.get::<LocalSandboxProvider>("sandboxLocal").unwrap();
    let state = Arc::new(Mutex::new(GrantState::default()));
    *provider.internals.lock().unwrap() = SandboxInternals {
        platform: Some("win32".into()),
        windows_acl_runner_args: acl_args(),
        acl: Some(Arc::new(FakeAcl(state.clone()))),
        ..Default::default()
    };
    let ws = scratch("dsh-acl-grants-ws-");
    let handle = ctx.get::<SandboxHandle>("sandbox").unwrap();
    let confined = handle
        .confine(sv(&["true"]), session(SandboxMode::WorkspaceWrite, &ws, "mounted"), None)
        .await
        .unwrap();
    let temp = flag(&confined.argv, "--temp").unwrap();
    drop(provider);
    drop(handle);
    ctx.dispose_all().await;
    assert!(state.lock().unwrap().grants.iter().all(|grant| grant.lock().unwrap().disposed));
    assert!(!std::path::Path::new(&temp).exists());
    assert!(LocalSandboxProvider::new(&ctx, &json!({"runnerCommand": "x"})).is_err());
    let _ = std::fs::remove_dir_all(ws);
}

#[test]
fn fs_causes_name_libuvs_code_for_the_raw_os_error() {
    // Windows: libuv's table, where ERROR_ACCESS_DENIED is EPERM.
    assert_eq!(libuv_windows_error_code(5), Some("EPERM"));
    assert_eq!(libuv_windows_error_code(2), Some("ENOENT"));
    assert_eq!(libuv_windows_error_code(32), Some("EBUSY"));
    assert_eq!(libuv_windows_error_code(145), Some("ENOTEMPTY"));
    // ERROR_NOACCESS is EFAULT and ERROR_DIRECTORY is ENOENT in libuv, not
    // the EACCES / ENOTDIR an ErrorKind would suggest; a code libuv does
    // not list is UNKNOWN.
    assert_eq!(libuv_windows_error_code(998), Some("EFAULT"));
    assert_eq!(libuv_windows_error_code(267), Some("ENOENT"));
    assert_eq!(libuv_windows_error_code(1142), Some("UNKNOWN"));
    for (code, name) in [(6, "EBADF"), (1004, "EBADF"), (111, "ENAMETOOLONG"), (109, "EOF"), (8, "ENOMEM"), (14, "ENOMEM"), (50, "ENOTSUP"), (4392, "ENOENT")] {
        assert_eq!(libuv_windows_error_code(code), Some(name), "{code}");
    }
    assert_eq!(libuv_windows_error_code(99_999), None);
    // No raw code: the kind decides.
    let cause = io_cause(&std::io::Error::from(std::io::ErrorKind::NotFound), "realpath", "/missing");
    assert_eq!(cause.code.as_deref(), Some("ENOENT"));
    #[cfg(unix)]
    {
        // POSIX: the errno itself; EPERM is not folded into EACCES.
        let cause = io_cause(&std::io::Error::from_raw_os_error(libc::EPERM), "realpath", "/locked");
        assert_eq!(cause.code.as_deref(), Some("EPERM"));
        assert!(cause.message.starts_with("EPERM: "), "{}", cause.message);
        let cause = io_cause(&std::io::Error::from_raw_os_error(libc::EACCES), "realpath", "/locked");
        assert_eq!(cause.code.as_deref(), Some("EACCES"));
    }
}

#[test]
fn the_packaged_landlock_launcher_is_found_beside_the_installed_binary() {
    // The original's launcherPath(): bin/landlock-run of
    // @deepseek-ai/node-addon-system-<platform>-<arch>. The port finds it as
    // a resource folder or as the npm platform package of the install.
    use std::path::{Path, PathBuf};
    assert_eq!(landlock_platform_package("linux", "x86_64"), "@deepseek-ai/node-addon-system-linux-x64");
    assert_eq!(landlock_platform_package("linux", "aarch64"), "@deepseek-ai/node-addon-system-linux-arm64");
    assert_eq!(landlock_platform_package("macos", "aarch64"), "@deepseek-ai/node-addon-system-darwin-arm64");
    let package = "@deepseek-ai/node-addon-system-linux-x64";
    assert_eq!(
        landlock_launcher_candidates(Path::new("/opt/dsh/dsh"), package),
        [
            PathBuf::from("/opt/dsh/node-addon-system/bin/landlock-run"),
            PathBuf::from("/opt/dsh/node_modules/@deepseek-ai/node-addon-system-linux-x64/bin/landlock-run"),
        ]
    );
    assert_eq!(
        landlock_launcher_candidates(Path::new("/opt/dsh/runtime/cli/bin/dsh"), package),
        [
            PathBuf::from("/opt/dsh/runtime/cli/bin/node-addon-system/bin/landlock-run"),
            PathBuf::from("/opt/dsh/runtime/cli/bin/node_modules/@deepseek-ai/node-addon-system-linux-x64/bin/landlock-run"),
            PathBuf::from("/opt/dsh/node-addon-system/bin/landlock-run"),
            PathBuf::from("/opt/dsh/node_modules/@deepseek-ai/node-addon-system-linux-x64/bin/landlock-run"),
        ]
    );
    let root = tempfile::Builder::new().prefix("dsh-packaged-landlock-").tempdir().unwrap();
    let exe = root.path().join("runtime/cli/bin/dsh");
    assert_eq!(packaged_landlock_launcher_for(&exe, package), None);
    // The npm platform package layout, through a symlink: resolved once to
    // the physical file that the probe and every argv then name.
    let launcher = root.path().join("node_modules").join(package).join("bin/landlock-run");
    std::fs::create_dir_all(launcher.parent().unwrap()).unwrap();
    let target = root.path().join("landlock-run-real");
    std::fs::write(&target, b"").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &launcher).unwrap();
    #[cfg(not(unix))]
    std::fs::copy(&target, &launcher).unwrap();
    let physical = if cfg!(unix) { &target } else { &launcher };
    // Node's `realpath` spelling: no `\\?\` prefix on Windows.
    let expected = dunce::canonicalize(physical).unwrap().to_str().unwrap().to_owned();
    assert_eq!(packaged_landlock_launcher_for(&exe, package), Some(expected));
    // A resource-folder copy at the same root wins over the npm layout.
    let resource = root.path().join("node-addon-system/bin/landlock-run");
    std::fs::create_dir_all(resource.parent().unwrap()).unwrap();
    std::fs::write(&resource, b"").unwrap();
    let expected = dunce::canonicalize(&resource).unwrap().to_str().unwrap().to_owned();
    assert_eq!(packaged_landlock_launcher_for(&exe, package), Some(expected));
}
