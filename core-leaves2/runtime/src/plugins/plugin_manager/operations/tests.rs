//! operations.spec.ts cases of the service execution, run against a fake
//! pnpm script (the original mocks execa with the same per-command answers).
use super::*;
use std::fs;
use std::os::unix::fs::PermissionsExt;

pub(crate) struct Fixture {
    pub _home: tempfile::TempDir,
    pub dir: PathBuf,
    pub cwd: String,
    pub manager: PackageManager,
    pub fake: PathBuf,
}

/// A fake pnpm: `$FAKE/<command>.sh` runs for each command (view, add,
/// install, remove, config), with the arguments and the profile as cwd;
/// every call is appended to `$FAKE/calls`.
pub(crate) fn fixture() -> Fixture {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("profiles").join("test");
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("package.json"), "{\n  \"name\": \"dsh-profile-test\",\n  \"private\": true,\n  \"dependencies\": {},\n  \"dsh\": {\n    \"profile\": {\n      \"bundles\": []\n    }\n  }\n}\n").unwrap();
    let fake = home.path().join("fake");
    fs::create_dir_all(&fake).unwrap();
    let script = home.path().join("pnpm");
    fs::write(
        &script,
        "#!/bin/sh\necho \"$*\" >> \"$FAKE/calls\"\nfor a in \"$@\"; do case \"$a\" in -*) ;; *) cmd=$a; break;; esac; done\nif [ -f \"$FAKE/$cmd.sh\" ]; then . \"$FAKE/$cmd.sh\"; fi\nexit 0\n",
    )
    .unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o755)).unwrap();
    let manager = PackageManager {
        command: script.to_string_lossy().into_owned(),
        args: vec![],
        env: vec![("FAKE".into(), fake.to_string_lossy().into_owned())],
    };
    let cwd = home.path().to_string_lossy().into_owned();
    Fixture { _home: home, dir, cwd, manager, fake }
}

impl Fixture {
    pub fn on(&self, command: &str, script: &str) {
        fs::write(self.fake.join(format!("{command}.sh")), script).unwrap();
    }
    pub fn calls(&self) -> Vec<String> {
        fs::read_to_string(self.fake.join("calls")).unwrap_or_default().lines().map(str::to_owned).collect()
    }
    pub async fn run(&self, args: &[&str], expected: Option<(&str, &str)>, idle: Option<u64>) -> (PackageResult, String) {
        let mut streamed = String::new();
        let args: Vec<String> = args.iter().map(|s| s.to_string()).collect();
        let result = run_profile_pnpm(
            &self.dir,
            &self.cwd,
            &args,
            RunOptions {
                manager: &self.manager,
                signal: None,
                output_bytes: 16384,
                on_output: &mut |text, _| streamed.push_str(text),
                idle_timeout_ms: idle,
                lookup_timeout_ms: None,
                expected: expected.map(|(n, v)| (n.to_owned(), v.to_owned())),
            },
        )
        .await
        .unwrap();
        (result, streamed)
    }
    pub fn manifest(&self) -> Value {
        read_manifest(&self.dir).unwrap()
    }
}

/// A shell snippet that installs `name@version` with `manifest_extra` fields into node_modules and saves it.
pub(crate) fn install_script(name: &str, version: &str, manifest_extra: &str) -> String {
    format!(
        "mkdir -p node_modules/{name}\nprintf '%s' '{{\"name\":\"{name}\",\"version\":\"{version}\"{manifest_extra}}}' > node_modules/{name}/package.json\nprintf '%s' '{{\"name\":\"dsh-profile-test\",\"dependencies\":{{\"{name}\":\"^{version}\"}},\"dsh\":{{\"profile\":{{\"bundles\":[]}}}}}}' > package.json\n"
    )
}

const BUNDLE: &str = r#","dsh":{"bundle":{"patch":"./p.yml"}}"#;

#[tokio::test]
async fn rejects_a_registry_spec_the_lookup_denies_without_installing_it() {
    let f = fixture();
    f.on("view", r#"echo '{"name":"plugin","version":"1.0.0","engines":{"dsh":">=999.0.0"}}'"#);
    let before = fs::read_to_string(f.dir.join("package.json")).unwrap();
    let (result, streamed) = f.run(&["add", "plugin@1.0.0"], None, None).await;
    assert_eq!(result["exitCode"], 1);
    assert!(result["output"].as_str().unwrap().contains("dsh: installation rejected:"));
    assert!(result["output"].as_str().unwrap().ends_with("dsh: nothing was installed.\n"));
    assert_eq!(result["incompatible"][0]["name"], "plugin");
    assert!(streamed.contains("nothing was installed"));
    assert!(f.calls().iter().all(|call| !call.starts_with("add")), "{:?}", f.calls());
    assert_eq!(fs::read_to_string(f.dir.join("package.json")).unwrap(), before);
    let view = f.calls().into_iter().find(|c| c.starts_with("view")).unwrap();
    assert_eq!(view, "view plugin@1.0.0 name version engines peerDependencies --json --config.fetch-retries=0");
}

#[tokio::test]
async fn reads_the_last_match_of_a_range_lookup_and_anchors_path_specs() {
    let f = fixture();
    f.on("view", r#"echo '[{"name":"p","version":"1.0.0","engines":{"dsh":">=999.0.0"}},{"name":"p","version":"1.1.0"}]'"#);
    let (result, _) = f.run(&["add", "p@^1", "--registry=https://r.example/"], None, None).await;
    assert_eq!(result["exitCode"], 0);
    assert!(f.calls().iter().any(|c| c == "view p@^1 name version engines peerDependencies --json --registry=https://r.example/ --config.fetch-retries=0"));
    let (result, _) = f.run(&["add", "./local", "--save-exact"], None, None).await;
    assert_eq!(result["exitCode"], 0);
    let expected = format!("add {}/local --save-exact", f.cwd);
    assert!(f.calls().contains(&expected), "{:?}", f.calls());
    assert_eq!(anchor_path_spec("file:../x", "/a/b"), "file:/a/x");
    assert_eq!(anchor_path_spec("x@1", "/a/b"), "x@1");
}

#[tokio::test]
async fn rejects_an_incompatible_installed_manifest_and_restores_the_profile_files() {
    let f = fixture();
    fs::write(f.dir.join("pnpm-lock.yaml"), "lockfileVersion: '9.0'\n").unwrap();
    let before = fs::read_to_string(f.dir.join("package.json")).unwrap();
    f.on("add", &install_script("plugin", "1.0.0", r#","engines":{"dsh":">=999.0.0"}"#));
    let (result, _) = f.run(&["add", "github:o/plugin"], None, None).await;
    assert_eq!(result["exitCode"], 1);
    assert_eq!(result["incompatible"][0]["name"], "plugin");
    assert!(result["output"].as_str().unwrap().contains("restored package.json, pnpm-lock.yaml, and node_modules"));
    assert_eq!(fs::read_to_string(f.dir.join("package.json")).unwrap(), before);
    assert!(f.calls().iter().any(|c| c == "install --frozen-lockfile"));
}

#[tokio::test]
async fn repairs_a_profile_without_a_lockfile_and_reports_a_failed_repair() {
    let f = fixture();
    f.on("add", &install_script("plugin", "1.0.0", r#","engines":{"dsh":">=999.0.0"}"#));
    f.on("install", "exit 1");
    let (result, _) = f.run(&["add", "github:o/plugin"], None, None).await;
    assert!(f.calls().iter().any(|c| c == "install --config.lockfile=false"));
    assert!(result["output"].as_str().unwrap().contains("but node_modules could not be reinstalled; run 'dsh plugin install'"));
}

#[tokio::test]
async fn expected_package_checks() {
    // Another version: undone as unexpected.
    let f = fixture();
    f.on("add", &install_script("plugin", "1.0.1", BUNDLE));
    let (result, _) = f.run(&["add", "plugin@1.0.0"], Some(("plugin", "1.0.0")), None).await;
    assert_eq!(result["exitCode"], 1);
    assert_eq!(result["unmet"], "unexpected-package");
    assert!(result["output"].as_str().unwrap().contains("plugin@1.0.1 is installed where plugin@1.0.0 was expected"));
    // No bundle declaration.
    let f = fixture();
    f.on("add", &install_script("plugin", "1.0.0", ""));
    let (result, _) = f.run(&["add", "plugin@1.0.0"], Some(("plugin", "1.0.0")), None).await;
    assert_eq!(result["unmet"], "not-bundle");
    assert!(result["output"].as_str().unwrap().contains("plugin@1.0.0 declares no bundle"));
    // Nothing installed.
    let f = fixture();
    let (result, _) = f.run(&["add", "plugin@1.0.0"], Some(("plugin", "1.0.0")), None).await;
    assert_eq!(result["unmet"], "unexpected-package");
    assert!(result["output"].as_str().unwrap().contains("plugin@1.0.0 is not installed"));
    // The expected bundle with a loadable patch.
    let f = fixture();
    f.on("add", &format!("{}printf -- '- insert: []\\n' > node_modules/plugin/p.yml\n", install_script("plugin", "1.0.0", BUNDLE)));
    let (result, _) = f.run(&["add", "plugin@1.0.0"], Some(("plugin", "1.0.0")), None).await;
    assert_eq!(result["exitCode"], 0, "{result:?}");
    assert!(result.get("unmet").is_none());
    assert_eq!(f.manifest()["dependencies"]["plugin"], "^1.0.0");
}

#[tokio::test]
async fn an_expected_bundle_whose_patch_cannot_load_is_undone() {
    let f = fixture();
    f.on("add", &install_script("plugin", "1.0.0", BUNDLE));
    let (result, _) = f.run(&["add", "plugin@1.0.0"], Some(("plugin", "1.0.0")), None).await;
    assert_eq!(result["exitCode"], 1);
    assert!(result["output"].as_str().unwrap().contains("Cannot validate installed package plugin"));
}

#[tokio::test]
async fn refuses_while_a_recorded_run_is_active_and_clears_a_stopped_one() {
    let f = fixture();
    fs::create_dir_all(f.dir.join(".plugin-manager")).unwrap();
    let me = std::process::id();
    fs::write(f.dir.join(".plugin-manager/run.json"), format!("{{\"pid\":{me},\"grouped\":false}}\n")).unwrap();
    let (result, _) = f.run(&["add", "x"], None, None).await;
    assert_eq!(result["exitCode"], 1);
    assert!(result["output"].as_str().unwrap().starts_with(&format!("dsh: process {me}, started by an earlier package operation")));
    assert!(f.calls().is_empty());
    fs::write(f.dir.join(".plugin-manager/run.json"), "{\"pid\":99999999,\"grouped\":false}\n").unwrap();
    let (result, _) = f.run(&["add", "x"], None, None).await;
    assert_eq!(result["exitCode"], 0);
    assert!(!f.dir.join(".plugin-manager/run.json").exists());
    for record in ["not json", "null", "{\"pid\":0,\"grouped\":false}", "{\"pid\":12,\"grouped\":\"no\"}"] {
        fs::write(f.dir.join(".plugin-manager/run.json"), record).unwrap();
        let (result, _) = f.run(&["add", "x"], None, None).await;
        assert!(result["output"].as_str().unwrap().contains("does not name a package run"), "{record}");
    }
}

#[tokio::test]
async fn terminates_a_silent_run_and_bounds_its_output() {
    let f = fixture();
    f.on("add", "echo started\nsleep 30\n");
    let (result, _) = f.run(&["add", "x"], None, Some(300)).await;
    assert_eq!(result["timedOut"], true);
    assert!(result["output"].as_str().unwrap().ends_with("dsh: pnpm printed nothing for 300ms and was terminated\n"));
    assert_ne!(result["exitCode"], 0);
    assert!(!f.dir.join(".plugin-manager/run.json").exists());
    let log = fs::read_to_string(result["logPath"].as_str().unwrap()).unwrap();
    assert!(log.starts_with("started\n"));
}

#[tokio::test]
async fn bounds_output_while_keeping_the_complete_log() {
    let f = fixture();
    f.on("add", "i=0; while [ $i -lt 100 ]; do echo line-$i; i=$((i+1)); done; exit 2");
    let mut streamed = String::new();
    let result = run_profile_pnpm(
        &f.dir,
        &f.cwd,
        &["add".into(), "x".into()],
        RunOptions {
            manager: &f.manager,
            signal: None,
            output_bytes: 30,
            on_output: &mut |text, _| streamed.push_str(text),
            idle_timeout_ms: None,
            lookup_timeout_ms: None,
            expected: None,
        },
    )
    .await
    .unwrap();
    assert_eq!(result["exitCode"], 2);
    assert_eq!(result["truncated"], true);
    assert_eq!(result["output"].as_str().unwrap().len(), 30);
    assert!(result["output"].as_str().unwrap().ends_with("line-99\n"));
    let log = fs::read_to_string(result["logPath"].as_str().unwrap()).unwrap();
    assert!(log.starts_with("line-0\n") && log.ends_with("line-99\n"));
    assert!(streamed.contains("line-50"));
}

#[tokio::test]
async fn reports_a_missing_pnpm_by_its_spawn_failure() {
    let mut f = fixture();
    f.manager.command = "/nonexistent/pnpm".into();
    let (result, _) = f.run(&["remove", "x"], None, None).await;
    assert_eq!(result["exitCode"], 127);
    assert_eq!(result["output"], "Command failed with ENOENT: /nonexistent/pnpm remove x\nspawn /nonexistent/pnpm ENOENT");
}

#[tokio::test]
async fn views_packages_and_reads_the_profile_registry() {
    let f = fixture();
    f.on("view", "echo '{\"name\":\"x\"}'; echo warn >&2; exit 0");
    let view = view_profile_package(&f.dir, "x@1", &f.manager, &["name", "version"], &Some("https://r.example/".into()), 5000, None).await;
    assert_eq!(view.exit_code, Some(0));
    assert_eq!(view.stdout, "{\"name\":\"x\"}");
    assert_eq!(view.stderr, "warn");
    assert!(!view.timed_out && view.cause.is_none());
    assert!(f.calls().contains(&"view x@1 name version --json --registry=https://r.example/ --config.fetch-retries=0".to_owned()));
    f.on("view", "sleep 5");
    let slow = view_profile_package(&f.dir, "x", &f.manager, &["name"], &None, 200, None).await;
    assert!(slow.timed_out && slow.exit_code.is_none() && slow.cause.is_none());
    f.on("config", "echo 'notice: something'; echo 'https://registry.example/'");
    assert_eq!(read_profile_registry(&f.dir, &f.manager, 5000).await.as_deref(), Some("https://registry.example/"));
    f.on("config", "echo undefined");
    assert_eq!(read_profile_registry(&f.dir, &f.manager, 5000).await, None);
    f.on("config", "exit 1");
    assert_eq!(read_profile_registry(&f.dir, &f.manager, 5000).await, None);
    let mut missing = f.manager.clone();
    missing.command = "/nonexistent/pnpm".into();
    let view = view_profile_package(&f.dir, "x", &missing, &["name"], &None, 5000, None).await;
    assert_eq!(view.cause.as_ref().map(|c| c.1), Some(Some("ENOENT")));
}
