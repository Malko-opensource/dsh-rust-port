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
        home: f.dir.clone(),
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
    assert_eq!(plugin["rows"], json!([{"rowId": "plugin-row", "moduleName": "plugin", "meta": {"title": "plugin", "description": "A local bundle"}}]));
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
    assert_eq!(h.manager.wait_for_install("none").await, None);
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
