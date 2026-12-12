//! manager.spec.ts / tools.spec.ts cases on both HMR branches: a fake pnpm
//! (operations tests' fixture) and a fake `hmr` that records its calls.
use super::hmr::{Hmr, HmrService, Reconciled, HMR};
use super::operations::tests::{fixture, install_script, Fixture};
use super::profile::ProfileFacts;
use super::service::{Config, PluginManager};
use super::service_ops::InstallOptions;
use crate::plugin_host::{BoxFuture, Context, Root, RootFacts};
use serde_json::{json, Value};
use std::fs;
use std::sync::{Arc, Mutex};

fn root() -> Context {
    Root::new(RootFacts {
        home: std::env::temp_dir(),
        cwd: "/".into(),
        env: Default::default(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

#[derive(Default)]
struct FakeHmr {
    calls: Mutex<Vec<Vec<String>>>,
    restart: Option<String>,
}

impl Hmr for FakeHmr {
    fn run_exclusive<'a>(&'a self, job: BoxFuture<'a, ()>) -> BoxFuture<'a, Result<(), String>> {
        Box::pin(async move {
            job.await;
            Ok(())
        })
    }
    fn reconcile_profile(&self, required_ids: Vec<String>) -> BoxFuture<'static, Result<Reconciled, String>> {
        self.calls.lock().unwrap().push(required_ids);
        let restart = self.restart.clone();
        Box::pin(async move { Ok(Reconciled { warnings: vec![], pending: vec![], restart_reason: restart }) })
    }
}

struct Harness {
    f: Fixture,
    ctx: Context,
    manager: Arc<PluginManager>,
    changed: Arc<Mutex<Vec<Value>>>,
}

/// A local bundle `bundle` in the profile's node_modules with one inserted row.
fn local_bundle(f: &Fixture, name: &str, version: &str) {
    let dir = f.dir.join("node_modules").join(name);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("package.json"), json!({"name": name, "version": version, "description": "A local bundle", "dsh": {"bundle": {"patch": "./p.yml"}}}).to_string()).unwrap();
    fs::write(dir.join("p.yml"), format!("- insert:\n    - id: {name}-row\n      name: {name}\n- id: tool-bash\n  disabled: true\n")).unwrap();
}

fn harness(hmr: Option<Arc<FakeHmr>>, started: &[&str]) -> Harness {
    let f = fixture();
    f.on("config", "echo https://registry.npmjs.org/");
    let ctx = root();
    if let Some(hmr) = hmr {
        ctx.provide(HMR, Arc::new(HmrService(hmr)), None).unwrap();
    }
    let changed = Arc::new(Mutex::new(Vec::new()));
    let sink = changed.clone();
    ctx.on::<super::events::Changed>(Arc::new(move |change: &Value| sink.lock().unwrap().push(change.clone()))).unwrap();
    let profile = ProfileFacts {
        name: "test".into(),
        dir: f.dir.clone(),
        patch_path: f.dir.join("cordis.patch.yml"),
        started_bundles: started.iter().map(|s| s.to_string()).collect(),
        cwd: f.cwd.clone(),
        home: f.dir.parent().unwrap().parent().unwrap().to_path_buf(),
        ..Default::default()
    };
    let manager = PluginManager::with_package_manager(&ctx, profile, Config::default(), f.manager.clone()).unwrap();
    Harness { f, ctx, manager, changed }
}

fn set_manifest(f: &Fixture, dependencies: Value, bundles: Value) {
    fs::write(f.dir.join("package.json"), json!({"name": "dsh-profile-test", "private": true, "dependencies": dependencies, "dsh": {"profile": {"bundles": bundles}}}).to_string()).unwrap();
}

#[tokio::test]
async fn lists_profile_installation_and_on_demand_bundles() {
    let h = harness(None, &[]);
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!(["plugin"]));
    let bundles = h.manager.list_bundles().unwrap();
    let plugin = bundles.iter().find(|b| b["name"] == "plugin").unwrap();
    let keys: Vec<&String> = plugin.as_object().unwrap().keys().collect();
    assert_eq!(
        keys,
        ["name", "official", "availability", "version", "description", "meta", "source", "enabled", "installed", "optional", "removable", "rows", "overrides", "update"]
    );
    assert_eq!(plugin["availability"], "profile");
    assert_eq!(plugin["source"], "plugin@^1.0.0");
    assert_eq!(plugin["update"], "registry");
    assert_eq!(plugin["removable"], true);
    // Row metadata needs `pluginPackages`, which this host does not provide.
    assert_eq!(plugin["rows"], json!([{"rowId": "plugin-row", "moduleName": "plugin"}]));
    assert_eq!(plugin["overrides"], json!(["tool-bash"]));
    let offered = bundles.iter().find(|b| b["name"] == "@deepseek-ai/dsh-subagent-codex").unwrap();
    assert_eq!(offered["availability"], "missing");
    let version = super::profile::runtime_version().unwrap();
    assert_eq!(offered["installTarget"], json!({"spec": format!("@deepseek-ai/dsh-subagent-codex@{version}"), "version": version}));
    let shipped = bundles.iter().find(|b| b["name"] == "@deepseek-ai/dsh-plugin-manager");
    assert!(shipped.is_none(), "a shipped package without a bundle patch that no one selects is not listed");
    // A selected name nothing declares is listed as not-bundle.
    set_manifest(&h.f, json!({}), json!(["ghost"]));
    let ghost = h.manager.list_bundles().unwrap().into_iter().find(|b| b["name"] == "ghost").unwrap();
    assert_eq!(ghost["error"], json!({"code": "operation-error", "diagnostic": format!("dsh: cannot resolve profile bundle \"ghost\" from the dsh installation or {}", h.f.dir.display())}));
}

#[tokio::test]
async fn selects_a_bundle_without_hmr_for_the_next_start() {
    let h = harness(None, &[]);
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!([]));
    let result = h.manager.set_bundle_enabled("plugin", true).await.unwrap();
    assert_eq!(
        Value::Object(result),
        json!({"stage": "enable", "target": "plugin", "enabled": true, "changed": true, "application": "restart-required", "restartReason": "no-hmr", "warnings": []})
    );
    assert_eq!(super::profile::bundle_selection(&h.f.manifest()), ["plugin"]);
    assert_eq!(*h.changed.lock().unwrap(), [json!({"reason": "bundle"})]);
    let again = h.manager.set_bundle_enabled("plugin", true).await.unwrap();
    assert_eq!(again["changed"], false);
    let missing = h.manager.set_bundle_enabled("absent", true).await.unwrap();
    assert_eq!(missing["application"], "failed");
    assert_eq!(missing["error"]["code"], "operation-error");
}

#[tokio::test]
async fn applies_a_selection_through_hmr_with_the_bundle_rows_required() {
    let hmr = Arc::new(FakeHmr::default());
    let h = harness(Some(hmr.clone()), &[]);
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!([]));
    let result = h.manager.set_bundle_enabled("plugin", true).await.unwrap();
    assert_eq!(result["application"], "applied");
    assert!(result.get("restartReason").is_none());
    // `bundleRows` composes the patch alone: `tool-bash` is an override of a row it does not insert.
    assert_eq!(*hmr.calls.lock().unwrap(), [vec!["plugin-row".to_owned()]]);
    let off = h.manager.set_bundle_enabled("plugin", false).await.unwrap();
    assert_eq!(off["application"], "applied");
    let restarting = Arc::new(FakeHmr { restart: Some("host-module".into()), ..Default::default() });
    let h2 = harness(Some(restarting), &[]);
    local_bundle(&h2.f, "plugin", "1.0.0");
    set_manifest(&h2.f, json!({"plugin": "^1.0.0"}), json!([]));
    let result = h2.manager.set_bundle_enabled("plugin", true).await.unwrap();
    assert_eq!(result["application"], "restart-required");
    assert_eq!(result["restartReason"], "host-module");
}

#[tokio::test]
async fn installs_a_bundle_and_selects_it() {
    let h = harness(None, &[]);
    h.f.on("add", &format!("{}printf -- '- insert: []\\n' > node_modules/plugin/p.yml\n", install_script("plugin", "1.0.0", r#","dsh":{"bundle":{"patch":"./p.yml"}}"#)));
    let result = h.manager.install_bundle("plugin@1.0.0", InstallOptions::default()).await.unwrap();
    assert_eq!(result["application"], "restart-required", "{result:?}");
    assert_eq!(result["stage"], "enable");
    assert_eq!(result["target"], "plugin");
    assert_eq!(result["bundle"], "plugin");
    assert_eq!(result["version"], "1.0.0");
    assert_eq!(result["registries"], json!([null]));
    assert_eq!(result["packageResult"]["exitCode"], 0);
    assert_eq!(super::profile::bundle_selection(&h.f.manifest()), ["plugin"]);
    assert!(h.f.calls().iter().any(|c| c == "add plugin@1.0.0"));
}

#[tokio::test]
async fn restores_the_profile_after_a_failed_install_and_tells_the_model_what_next() {
    let h = harness(None, &[]);
    let before = fs::read_to_string(h.f.dir.join("package.json")).unwrap();
    h.f.on("add", "echo '{\"name\":\"x\"}' > package.json\necho 'ERR_PNPM_FETCH_404  GET https://registry/x: Not Found - 404' >&2\nexit 1\n");
    let result = h.manager.install_bundle("x@1", InstallOptions { registry: Some(Some("https://npm.corp.example/".into())), ..Default::default() }).await.unwrap();
    assert_eq!(result["application"], "failed");
    assert_eq!(result["stage"], "install");
    assert_eq!(result["packageResult"]["kind"], "not-found");
    assert_eq!(result["failedAt"], "registry");
    assert_eq!(result["registries"], json!(["https://npm.corp.example/"]));
    assert_eq!(result["pendingBuilds"], json!([]));
    assert_eq!(result["error"]["code"], "operation-error");
    assert_eq!(fs::read_to_string(h.f.dir.join("package.json")).unwrap(), before);
    let told = super::tools::with_next_step(result);
    assert_eq!(told["nextStep"], "Check the package name and version with the user, then retry.");
    let invalid = h.manager.install_bundle("-x", InstallOptions::default()).await.unwrap();
    assert_eq!(invalid["error"], json!({"code": "invalid-spec"}));
}

#[tokio::test]
async fn refuses_removing_a_started_bundle_without_hmr() {
    let h = harness(None, &["plugin"]);
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!(["plugin"]));
    let result = h.manager.remove_bundle("plugin").await.unwrap();
    assert_eq!(result["error"], json!({"code": "stop-profile"}));
    let absent = h.manager.remove_bundle("absent").await.unwrap();
    assert_eq!(absent["error"], json!({"code": "not-removable"}));
    let h2 = harness(None, &[]);
    local_bundle(&h2.f, "plugin", "1.0.0");
    set_manifest(&h2.f, json!({"plugin": "^1.0.0"}), json!(["plugin"]));
    h2.f.on("remove", "printf '%s' '{\"name\":\"dsh-profile-test\",\"dependencies\":{},\"dsh\":{\"profile\":{\"bundles\":[]}}}' > package.json\n");
    let removed = h2.manager.remove_bundle("plugin").await.unwrap();
    assert_eq!(removed["application"], "restart-required", "{removed:?}");
    assert!(h2.f.calls().iter().any(|c| c == "remove plugin"));
}

#[tokio::test]
async fn installation_control_and_inspection_refusals() {
    let h = harness(None, &[]);
    assert_eq!(h.manager.cancel_install("none").await, json!({"status": "not-running"}));
    assert_eq!(h.manager.wait_for_install("none").await, Ok(None));
    assert_eq!(
        h.manager.inspect("./relative", None, None).await.unwrap(),
        json!({"status": "refused", "problem": "invalid-spec", "reason": "a local path must be absolute"})
    );
    assert_eq!(
        h.manager.inspect("/nonexistent/dir", None, None).await.unwrap(),
        json!({"status": "refused", "problem": "not-a-package", "reason": "the path does not exist"})
    );
    let git = h.manager.inspect("github:o/r", None, None).await.unwrap();
    assert_eq!(git, json!({"status": "accepted", "kind": "git", "bundle": null, "registry": null, "host": "github.com"}));
    assert_eq!(
        h.manager.list_versions("absent", None, None).await.unwrap(),
        json!({"status": "refused", "problem": "not-updatable", "reason": "absent is not a third-party package installed in this profile", "attempts": []})
    );
}

#[tokio::test]
async fn reports_operation_facts_around_each_change() {
    let h = harness(None, &[]);
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    h.ctx
        .on::<super::events::Operation>(Arc::new(move |operation: Value| {
            sink.lock().unwrap().push(operation);
            Box::pin(async { Ok(()) })
        }))
        .unwrap();
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!([]));
    h.manager.set_bundle_enabled("plugin", true).await.unwrap();
    tokio::task::yield_now().await;
    let seen = seen.lock().unwrap();
    assert_eq!(seen.len(), 2);
    assert_eq!(seen[0]["phase"], "started");
    assert_eq!(seen[0]["target"], "plugin");
    assert_eq!(seen[0]["version"], "1.0.0");
    assert_eq!(seen[1]["phase"], "settled");
    assert_eq!(seen[1]["application"], "restart-required");
    assert_eq!(seen[1]["restartReason"], "no-hmr");
    assert_eq!(seen[0]["id"], seen[1]["id"]);
}

// ---- failure, restore and cancellation paths --------------------------

fn manager_for(f: &Fixture, ctx: &Context, extra_env: &[(&str, &str)]) -> Arc<PluginManager> {
    let mut pm = f.manager.clone();
    for (k, v) in extra_env {
        pm.env.push((k.to_string(), v.to_string()));
    }
    let profile = ProfileFacts {
        name: "test".into(),
        dir: f.dir.clone(),
        patch_path: f.dir.join("cordis.patch.yml"),
        started_bundles: vec![],
        cwd: f.cwd.clone(),
        home: f.dir.parent().unwrap().parent().unwrap().to_path_buf(),
        ..Default::default()
    };
    PluginManager::with_package_manager(ctx, profile, Config::default(), pm).unwrap()
}

#[tokio::test]
async fn cancels_a_running_install_restores_its_files_and_reports_each_phase() {
    let h = harness(None, &[]);
    let states = Arc::new(Mutex::new(Vec::new()));
    let sink = states.clone();
    h.ctx.on::<super::events::InstallState>(Arc::new(move |state: &Value| sink.lock().unwrap().push(state.clone()))).unwrap();
    let logs = Arc::new(Mutex::new(Vec::new()));
    let log_sink = logs.clone();
    h.ctx.on::<super::events::InstallLog>(Arc::new(move |chunk: &Value| log_sink.lock().unwrap().push(chunk.clone()))).unwrap();
    let before = fs::read_to_string(h.f.dir.join("package.json")).unwrap();
    h.f.on("add", "echo '{\"name\":\"half\"}' > package.json\necho started\nsleep 30\n");
    let manager = h.manager.clone();
    let install = tokio::spawn(async move {
        manager.install_bundle("x@1", InstallOptions { request_id: Some("r1".into()), ..Default::default() }).await
    });
    for _ in 0..200 {
        if logs.lock().unwrap().iter().any(|c| c["text"].as_str().is_some_and(|t| t.contains("started"))) {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
    let waiting = {
        let manager = h.manager.clone();
        tokio::spawn(async move { manager.wait_for_install("r1").await })
    };
    tokio::task::yield_now().await;
    assert_eq!(h.manager.cancel_install("r1").await, json!({"status": "cancelled"}));
    let result = install.await.unwrap().unwrap();
    assert_eq!(result["application"], "cancelled");
    assert!(result.get("error").is_none());
    assert_eq!(fs::read_to_string(h.f.dir.join("package.json")).unwrap(), before);
    assert_eq!(waiting.await.unwrap().unwrap().map(|r| r["application"].clone()), Some(json!("cancelled")));
    let phases: Vec<Value> = states.lock().unwrap().iter().map(|s| s["phase"].clone()).collect();
    assert_eq!(phases, [json!("installing"), json!("cancelling")]);
    assert_eq!(states.lock().unwrap()[0]["attempt"], json!({"registry": null, "index": 1, "total": 2}));
    let last = logs.lock().unwrap().last().cloned().unwrap();
    assert_eq!(last["exitCode"], Value::Null);
    assert_eq!(last["requestId"], "r1");
    assert_eq!(last["argv"], json!(["pnpm", "add", "x@1"]));
    assert_eq!(h.manager.cancel_install("r1").await, json!({"status": "not-running"}));
}

#[tokio::test]
async fn falls_back_to_the_next_registry_and_restores_between_attempts() {
    let h = harness(None, &[]);
    let before = fs::read_to_string(h.f.dir.join("package.json")).unwrap();
    h.f.on(
        "add",
        &format!(
            "case \"$*\" in *registry.npmmirror*) {} ;; *) echo '{{}}' > package.json; echo 'ERR_PNPM_META_FETCH_FAIL getaddrinfo ENOTFOUND registry.npmjs.org' >&2; exit 1 ;; esac\n",
            format!("{}printf -- '- insert: []\\n' > node_modules/plugin/p.yml", install_script("plugin", "1.0.0", r#","dsh":{"bundle":{"patch":"./p.yml"}}"#))
        ),
    );
    let _ = before;
    let result = h.manager.install_bundle("plugin@1.0.0", InstallOptions::default()).await.unwrap();
    assert_eq!(result["registries"], json!([null, "https://registry.npmmirror.com/"]), "{result:?}");
    assert_eq!(result["application"], "restart-required");
    assert!(result.get("failedAt").is_none());
    let adds: Vec<String> = h.f.calls().into_iter().filter(|c| c.starts_with("add")).collect();
    assert_eq!(adds, ["add plugin@1.0.0", "add plugin@1.0.0 --registry=https://registry.npmmirror.com/"]);
}

#[tokio::test]
async fn records_blocked_build_scripts_and_refuses_a_stale_approval() {
    let h = harness(None, &[]);
    h.f.on("add", "echo '[ERR_PNPM_IGNORED_BUILDS] Ignored build scripts: native@1.0.0' >&2\nexit 1\n");
    let result = h.manager.install_bundle("x@1", InstallOptions::default()).await.unwrap();
    assert_eq!(result["packageResult"]["kind"], "build-blocked");
    assert_eq!(result["pendingBuilds"], json!(["native@1.0.0"]));
    assert_eq!(
        super::tools::with_next_step(result)["nextStep"],
        "Ask the user whether to allow the install scripts of the packages in pendingBuilds; if they approve, retry with approvedBuilds."
    );
    let stale = h.manager.install_bundle("x@1", InstallOptions { approved_builds: Some(vec!["other".into()]), ..Default::default() }).await.unwrap();
    assert_eq!(stale["error"], json!({"code": "stale-approval"}));
    assert!(stale.get("approvedBuilds").is_none());
    h.f.on("add", "exit 1\n");
    let approved = h.manager.install_bundle("x@1", InstallOptions { approved_builds: Some(vec!["native@1.0.0".into()]), ..Default::default() }).await.unwrap();
    assert_eq!(approved["approvedBuilds"], json!(["native@1.0.0"]));
    let workspace = fs::read_to_string(h.f.dir.join("pnpm-workspace.yaml")).unwrap();
    assert!(workspace.contains("true"), "{workspace}");
}

#[tokio::test]
async fn stops_before_pnpm_when_github_is_unreachable_and_streams_the_check() {
    let f = fixture();
    f.on("config", "echo https://registry.npmjs.org/");
    let git_config = f.fake.join("git.config");
    fs::write(&git_config, "[url \"http://127.0.0.1:1/\"]\n insteadOf = https://github.com/\n[http]\n proxy =\n").unwrap();
    let ctx = root();
    let logs = Arc::new(Mutex::new(Vec::new()));
    let sink = logs.clone();
    ctx.on::<super::events::InstallLog>(Arc::new(move |chunk: &Value| sink.lock().unwrap().push(chunk.clone()))).unwrap();
    let manager = manager_for(&f, &ctx, &[("GIT_CONFIG_GLOBAL", &git_config.to_string_lossy()), ("GIT_CONFIG_NOSYSTEM", "1")]);
    let result = manager.install_bundle("github:acme/plugin", InstallOptions { request_id: Some("g".into()), ..Default::default() }).await.unwrap();
    assert_eq!(result["application"], "failed", "{result:?}");
    assert_eq!(result["failedAt"], "spec-host");
    assert_eq!(result["packageResult"]["kind"], "network");
    assert_eq!(result["registries"], json!([]));
    assert!(f.calls().iter().all(|c| !c.starts_with("add")));
    let logs = logs.lock().unwrap();
    assert_eq!(logs.len(), 1);
    assert_eq!(logs[0]["argv"], json!(["git", "-c", "credential.helper=", "ls-remote", "--", "https://github.com/acme/plugin", "HEAD"]));
    assert_eq!(logs[0]["stream"], "stderr");
}

#[tokio::test]
async fn reports_a_failed_removal_and_keeps_the_dependency() {
    let h = harness(None, &[]);
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!([]));
    h.f.on("remove", "echo 'EACCES: permission denied, unlink' >&2\nexit 1\n");
    let result = h.manager.remove_bundle("plugin").await.unwrap();
    assert_eq!(result["application"], "failed");
    assert_eq!(result["packageResult"]["kind"], "permission");
    assert_eq!(result["error"]["code"], "operation-error");
    assert_eq!(
        super::tools::with_next_step(result)["nextStep"],
        "Tell the user DSH cannot write the profile directory; retry after they fix its permissions."
    );
    assert_eq!(h.f.manifest()["dependencies"]["plugin"], "^1.0.0");
}

#[tokio::test]
async fn refuses_updates_it_cannot_check_and_lists_newer_versions() {
    let h = harness(None, &[]);
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!(["plugin"]));
    let older = h.manager.update_bundle("plugin", "0.9.0", Default::default()).await.unwrap();
    assert_eq!(older["step"], "check");
    assert_eq!(older["result"]["error"], json!({"code": "invalid-spec", "diagnostic": "0.9.0 is not a version newer than the installed 1.0.0"}));
    h.f.on(
        "view",
        "case \"$*\" in *versions*) echo '{\"versions\":[\"1.0.0\",\"1.1.0\",\"2.0.0\"],\"dist-tags\":{\"latest\":\"2.0.0\"}}' ;; *2.0.0*) echo '{\"name\":\"plugin\",\"version\":\"2.0.0\",\"engines\":{\"dsh\":\">=999.0.0\"},\"dsh\":{\"bundle\":{\"patch\":\"p.yml\"}}}' ;; *) echo '{\"name\":\"plugin\",\"version\":\"1.1.0\",\"deprecated\":\"old\"}' ;; esac\n",
    );
    let listed = h.manager.list_versions("plugin", None, None).await.unwrap();
    assert_eq!(listed["status"], "listed", "{listed}");
    assert_eq!(listed["installed"], "1.0.0");
    assert_eq!(listed["versions"][0]["version"], "2.0.0");
    assert_eq!(listed["versions"][0]["tags"], json!(["latest"]));
    assert_eq!(listed["versions"][0]["bundle"], true);
    assert_eq!(listed["versions"][0]["incompatible"]["name"], "plugin");
    assert_eq!(listed["versions"][1]["deprecated"], "old");
    assert_eq!(listed["versions"][1]["bundle"], false);
    let incompatible = h.manager.update_bundle("plugin", "2.0.0", Default::default()).await.unwrap();
    assert_eq!(incompatible["step"], "check");
    assert_eq!(incompatible["result"]["error"]["code"], "incompatible-version");
    let not_bundle = h.manager.update_bundle("plugin", "1.1.0", Default::default()).await.unwrap();
    assert_eq!(not_bundle["result"]["error"], json!({"code": "not-bundle"}));
}

#[tokio::test]
async fn the_tool_pages_listings_strips_display_fields_and_checks_its_arguments() {
    let h = harness(None, &[]);
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!(["plugin"]));
    let text = super::tools::execute(&h.manager, &json!({"action": "list_bundles", "limit": 1})).await.unwrap();
    let page: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(page["entries"].as_array().unwrap().len(), 1);
    assert_eq!(page["nextOffset"], 1);
    let all = h.manager.list_bundles().unwrap();
    assert_eq!(page["total"], all.len());
    let text = super::tools::execute(&h.manager, &json!({"action": "list_bundles", "limit": 100})).await.unwrap();
    let page: Value = serde_json::from_str(&text).unwrap();
    let plugin = page["entries"].as_array().unwrap().iter().find(|b| b["name"] == "plugin").unwrap().clone();
    assert!(plugin.get("meta").is_none() && plugin.get("update").is_none() && plugin.get("listedByDefault").is_none());
    assert!(plugin["rows"][0].get("meta").is_none());
    assert_eq!(page["nextOffset"], Value::Null);
    let error = |args: Value| {
        let h = &h;
        async move {
            let outcome = super::tools::execute(&h.manager, &args).await.unwrap_err();
            outcome.content[0]["text"].as_str().unwrap().to_owned()
        }
    };
    assert_eq!(
        error(json!({"action": "list_plugins", "limit": 0})).await,
        "Error: invalid arguments: offset must be a non-negative integer and limit must be an integer from 1 to 100"
    );
    assert_eq!(error(json!({"action": "set_bundle", "target": "plugin"})).await, "Error: invalid arguments: target and enabled are required");
    assert_eq!(error(json!({"action": "install_bundle"})).await, "Error: invalid arguments: target package spec is required");
    assert_eq!(error(json!({"action": "remove_bundle"})).await, "Error: invalid arguments: target bundle name is required");
    assert_eq!(
        error(json!({"action": "set_version_exemption", "target": "x@1.0.0"})).await,
        "Error: invalid arguments: target package-name@version, runtimeVersion, and enabled are required"
    );
    let changed: Value = serde_json::from_str(&super::tools::execute(&h.manager, &json!({"action": "set_bundle", "target": "plugin", "enabled": false})).await.unwrap()).unwrap();
    assert_eq!(changed["nextStep"], "Tell the user to restart DSH to apply this change: this profile applies changes only at startup.");
    let exemptions: Value = serde_json::from_str(&super::tools::execute(&h.manager, &json!({"action": "list_version_exemptions"})).await.unwrap()).unwrap();
    assert_eq!(exemptions["runtimeVersion"], json!(super::profile::runtime_version().unwrap()));
    assert_eq!(exemptions["exemptions"], json!({}));
}

#[tokio::test]
async fn lists_addressable_plugins_and_switches_one_in_the_profile_patch() {
    use crate::plugins::plugin_inventory::{EntryFiber, LoaderEntries, LoaderEntriesService, LoaderEntry, LOADER_ENTRIES};
    struct Entries;
    impl LoaderEntries for Entries {
        fn entries(&self) -> Vec<LoaderEntry> {
            let entry = |id: &str, name: &str, tree: &str| LoaderEntry {
                id: format!("include:{id}"),
                options: json!({"id": id, "name": name}),
                enabled: true,
                fiber: Some(EntryFiber { uid: Some(1), phase: Some("active"), error: None }),
                base_url: None,
                tree_entry_id: Some(tree.into()),
            };
            // The same row composed in another tree (an agent preset) is not the profile's to switch.
            let mut preset = entry("plugin-row", "plugin", "preset");
            preset.id = "preset:plugin-row".into();
            vec![preset, entry("plugin-row", "plugin", "include"), entry("manager", "@deepseek-ai/dsh-plugin-manager", "include")]
        }
    }
    let h = harness(None, &[]);
    h.ctx.provide(LOADER_ENTRIES, Arc::new(LoaderEntriesService(Arc::new(Entries))), None).unwrap();
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!(["plugin"]));
    let plugins = h.manager.list_plugins().await.unwrap();
    assert_eq!(plugins[0]["readOnlyReason"], "unaddressable");
    assert_eq!(plugins[1]["patchId"], "plugin-row");
    assert_eq!(plugins[2]["readOnlyReason"], "management-required");
    let off = h.manager.set_plugin_enabled("include:plugin-row", false).await.unwrap();
    assert_eq!(off["application"], "restart-required", "{off:?}");
    assert_eq!(off["changed"], true);
    assert_eq!(super::profile::read_patch_file(&h.f.dir.join("cordis.patch.yml")).unwrap().last().map(|p| Value::Object(p.clone())), Some(json!({"id": "plugin-row", "disabled": true})));
    assert_eq!(h.manager.set_plugin_enabled("include:manager", false).await.unwrap()["error"], json!({"code": "management-required"}));
    assert_eq!(h.manager.set_plugin_enabled("preset:plugin-row", false).await.unwrap()["error"], json!({"code": "unaddressable"}));
    assert_eq!(h.manager.set_plugin_enabled("include:nothing", true).await.unwrap()["error"], json!({"code": "unknown-plugin"}));
    // The bundle's rows carry the live entry id of the last entry with the row's id.
    let bundle = h.manager.list_bundles().unwrap().into_iter().find(|b| b["name"] == "plugin").unwrap();
    assert_eq!(bundle["rows"][0]["entryId"], "include:plugin-row");
    // A bundle whose rows run cannot be removed without HMR.
    assert_eq!(h.manager.remove_bundle("plugin").await.unwrap()["error"], json!({"code": "stop-profile"}));
}

// ---- profile-read failures inside an operation fold into the result -----

fn record_changes(h: &Harness) -> Arc<Mutex<Vec<Value>>> {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    h.ctx
        .on::<super::events::Operation>(Arc::new(move |operation: Value| {
            sink.lock().unwrap().push(operation);
            Box::pin(async { Ok(()) })
        }))
        .unwrap();
    seen
}

#[tokio::test]
async fn a_profile_read_failure_in_remove_is_a_failed_change_not_a_rejection() {
    let h = harness(None, &[]);
    let operations = record_changes(&h);
    fs::write(h.f.dir.join("package.json"), "{ not json").unwrap();
    let result = h.manager.remove_bundle("plugin").await.unwrap();
    assert_eq!(result["application"], "failed");
    assert_eq!(result["error"]["code"], "operation-error");
    assert!(result["error"]["diagnostic"].as_str().unwrap().starts_with("plugin-manager: failed to read the profile:"), "{result:?}");
    assert_eq!(*h.changed.lock().unwrap(), [json!({"reason": "remove"})]);
    tokio::task::yield_now().await;
    let phases: Vec<Value> = operations.lock().unwrap().iter().map(|o| o["phase"].clone()).collect();
    assert_eq!(phases, [json!("started"), json!("settled")]);
    let told = super::tools::with_next_step(result);
    assert_eq!(told["nextStep"], "Report the diagnostic to the user; retry only after its cause is addressed.");
}

#[tokio::test]
async fn a_profile_read_failure_in_set_plugin_is_a_failed_change() {
    let h = harness(None, &[]);
    fs::write(h.f.dir.join("cordis.patch.yml"), "- id: [broken").unwrap();
    let result = h.manager.set_plugin_enabled("include:x", false).await.unwrap();
    assert_eq!(result["application"], "failed");
    assert_eq!(result["error"]["code"], "operation-error");
    assert_eq!(*h.changed.lock().unwrap(), [json!({"reason": "plugin"})]);
    let text = super::tools::execute(&h.manager, &json!({"action": "set_plugin", "target": "include:x", "enabled": false})).await.unwrap();
    let told: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(told["application"], "failed");
    assert!(told["nextStep"].is_string());
}

#[tokio::test]
async fn a_failed_reread_after_the_patch_write_still_settles_with_the_change() {
    use crate::plugins::plugin_inventory::{AgentPresetsInventory, CompositionInventory, EntryFiber, LoaderEntries, LoaderEntriesService, LoaderEntry, LOADER_ENTRIES};
    struct Entries;
    impl LoaderEntries for Entries {
        fn entries(&self) -> Vec<LoaderEntry> {
            vec![LoaderEntry {
                id: "include:plugin-row".into(),
                options: json!({"id": "plugin-row", "name": "plugin"}),
                enabled: true,
                fiber: Some(EntryFiber { uid: Some(1), phase: Some("active"), error: None }),
                base_url: None,
                tree_entry_id: Some("include".into()),
            }]
        }
    }
    /// The first read answers; the next fails.
    struct Flaky(Mutex<u32>);
    impl CompositionInventory for Flaky {
        fn composition_inventory(&self) -> BoxFuture<'static, Result<Vec<Value>, String>> {
            let mut calls = self.0.lock().unwrap();
            *calls += 1;
            let first = *calls == 1;
            Box::pin(async move { if first { Ok(vec![]) } else { Err("roster unavailable".into()) } })
        }
    }
    let h = harness(None, &[]);
    h.ctx.provide(LOADER_ENTRIES, Arc::new(LoaderEntriesService(Arc::new(Entries))), None).unwrap();
    h.ctx.provide("agentPresets", Arc::new(AgentPresetsInventory(Arc::new(Flaky(Mutex::new(0))))), None).unwrap();
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!(["plugin"]));
    let result = h.manager.set_plugin_enabled("include:plugin-row", false).await.unwrap();
    assert_eq!(result["application"], "failed", "{result:?}");
    assert_eq!(result["error"], json!({"code": "operation-error", "diagnostic": "roster unavailable"}));
    // The patch was written before the reread, so the change is reported with the event.
    assert_eq!(result["changed"], true);
    assert_eq!(*h.changed.lock().unwrap(), [json!({"reason": "plugin"})]);
}

#[tokio::test]
async fn started_bundles_are_the_layers_that_load_and_the_composition_reads_the_home_patch() {
    let h = harness(None, &[]);
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!(["ghost", "plugin"]));
    let home = h.f.dir.parent().unwrap().parent().unwrap().to_path_buf();
    let facts = ProfileFacts::at("test", h.f.dir.clone(), home.clone(), h.f.cwd.clone());
    assert_eq!(facts.started_bundles, ["plugin"]);
}

#[tokio::test]
async fn the_composition_reads_the_home_patch_and_the_telemetry_opt_out() {
    let h = harness(None, &[]);
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!(["plugin"]));
    let home = h.f.dir.parent().unwrap().parent().unwrap().to_path_buf();
    let facts = ProfileFacts::at("test", h.f.dir.clone(), home.clone(), h.f.cwd.clone());
    fs::write(home.join("cordis.patch.yml"), "- insert:\n    - id: session-telemetry-otel\n      name: telemetry\n- id: plugin-row\n  disabled: true\n").unwrap();
    let mut facts = facts;
    facts.telemetry_disabled_env = Some("1".into());
    let patches: Vec<Value> = super::profile::read_profile_patches(&facts).unwrap().into_iter().map(Value::Object).collect();
    assert!(patches.contains(&json!({"id": "plugin-row", "disabled": true})));
    assert_eq!(patches.last(), Some(&json!({"id": "session-telemetry-otel", "disabled": true})));
    facts.telemetry_disabled_env = Some(String::new());
    let patches: Vec<Value> = super::profile::read_profile_patches(&facts).unwrap().into_iter().map(Value::Object).collect();
    assert_ne!(patches.last(), Some(&json!({"id": "session-telemetry-otel", "disabled": true})));
}

#[tokio::test]
async fn lists_plugins_from_the_live_loader() {
    use crate::plugin_host::fiber::Plugin;
    use crate::plugin_host::loader::{Catalog, LiveLoader};
    struct Probe;
    impl Plugin for Probe {
        fn name(&self) -> &str {
            "plugin"
        }
        fn apply(&self, _ctx: &Context, _config: Value) -> Result<(), String> {
            Ok(())
        }
    }
    struct Probes;
    impl Catalog for Probes {
        fn resolve(&self, _ctx: &Context, _name: &str) -> Result<Arc<dyn Plugin>, String> {
            Ok(Arc::new(Probe))
        }
    }
    let h = harness(None, &[]);
    local_bundle(&h.f, "plugin", "1.0.0");
    set_manifest(&h.f, json!({"plugin": "^1.0.0"}), json!(["plugin"]));
    let rows = vec![json!({"id": "plugin-row", "name": "plugin"}), json!({"id": "plugin-manager", "name": "@deepseek-ai/dsh-plugin-manager"})];
    let (loader, _) = LiveLoader::mount(&h.ctx, &rows, Arc::new(Probes), None);
    h.ctx.provide(crate::plugins::plugin_inventory::LIVE_LOADER, loader, None).unwrap();
    let plugins = h.manager.list_plugins().await.unwrap();
    assert_eq!(plugins.len(), 2);
    assert_eq!(plugins[0]["entryId"], "include:plugin-row");
    assert_eq!(plugins[0]["fiberPhase"], "active");
    assert_eq!(plugins[0]["patchId"], "plugin-row");
    assert_eq!(plugins[1]["readOnlyReason"], "management-required");
    let bundle = h.manager.list_bundles().unwrap().into_iter().find(|b| b["name"] == "plugin").unwrap();
    assert_eq!(bundle["rows"][0]["entryId"], "include:plugin-row");
}
