//! plugin-reference.spec.ts.
use super::super::grammar::format_plugin_mention;
use super::*;
use std::sync::Mutex;

struct Fixture {
    _root: tempfile::TempDir,
    root: PathBuf,
}

fn fixture() -> Fixture {
    let root = tempfile::tempdir().unwrap();
    let real = std::fs::canonicalize(root.path()).unwrap();
    Fixture { _root: root, root: real }
}

fn bundle(name: &str, fields: Value) -> Value {
    let mut out = json!({"name": name, "official": false, "availability": "profile", "installed": true, "optional": false, "removable": true, "enabled": true, "rows": [], "overrides": []});
    for (key, value) in fields.as_object().unwrap() {
        out[key] = value.clone();
    }
    out
}

fn row(id: &str, entry: Option<&str>) -> Value {
    let mut out = json!({"rowId": id, "moduleName": format!("@acme/{id}")});
    if let Some(entry) = entry {
        out["entryId"] = json!(entry);
    }
    out
}

fn entry(id: &str, enabled: bool) -> Value {
    json!({"entryId": id, "moduleName": format!("@acme/{id}"), "enabled": enabled, "fiberPhase": if enabled { json!("active") } else { Value::Null }})
}

fn reader(root: &Path, bundles: Vec<Value>, entries: Vec<Value>, dirs: Vec<(&str, PathBuf)>, calls: Option<Arc<Mutex<Vec<Vec<String>>>>>) -> Reader {
    let dirs: HashMap<String, PathBuf> = dirs.into_iter().map(|(k, v)| (k.to_owned(), v)).collect();
    Reader {
        list_bundles: Box::new(move |names| {
            if let Some(calls) = &calls {
                calls.lock().unwrap().push(names);
            }
            let bundles = bundles.clone();
            Box::pin(async move { Ok(bundles) })
        }),
        read_inventory: Box::new(move || {
            let entries = entries.clone();
            Box::pin(async move { Ok(json!({"entries": entries})) })
        }),
        bundle_dir: Box::new(move |name| dirs.get(name).cloned().ok_or_else(|| format!("cannot resolve {name}"))),
        profile_dir: root.join("profile"),
        patch_path: root.join("profile").join("cordis.patch.yml"),
    }
}

fn plugins(reader: &Reader, text: &str) -> Value {
    let json = text.split("<referenced-plugins>\n").nth(1).unwrap().split("\n</referenced-plugins>").next().unwrap();
    let payload: Value = serde_json::from_str(json).unwrap();
    assert_eq!(payload["profileDir"], json!(reader.profile_dir.to_string_lossy()));
    assert_eq!(payload["patchPath"], json!(reader.patch_path.to_string_lossy()));
    payload["plugins"].clone()
}

async fn render(names: &[&str], reader: &Reader, cwd: Option<&str>) -> Value {
    let bundles = (reader.list_bundles)(names.iter().map(|s| s.to_string()).collect()).await.unwrap();
    let inventory = (reader.read_inventory)().await.unwrap();
    let references: Vec<PluginMentionReference> =
        names.iter().map(|n| PluginMentionReference { package_name: n.to_string(), label: n.to_string() }).collect();
    plugins(reader, &render_context(&references, Some(&bundles), &inventory, reader, cwd))
}

#[tokio::test]
async fn describes_an_installed_bundle_with_files_workspace_and_live_rows() {
    let f = fixture();
    let dir = f.root.join("workspace").join("acme");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("README.md"), "# Acme\n").unwrap();
    let rows = json!([row("live", Some("live")), row("off", Some("off")), row("declared", None)]);
    let source = reader(
        &f.root,
        vec![bundle("@acme/plugin", json!({"meta": {"title": {"en": "Acme", "zh": "插件"}}, "version": "1.2.3", "source": "link:/src/acme", "rows": rows}))],
        vec![entry("live", true), entry("off", false)],
        vec![("@acme/plugin", dir.clone())],
        None,
    );
    let workspace = f.root.join("workspace");
    assert_eq!(
        render(&["@acme/plugin"], &source, Some(&workspace.to_string_lossy())).await,
        json!([{
            "packageName": "@acme/plugin", "label": "@acme/plugin", "title": {"en": "Acme", "zh": "插件"}, "version": "1.2.3",
            "availability": "profile", "installed": true, "selected": true,
            "packageDir": dir.to_string_lossy(), "manifestPath": dir.join("package.json").to_string_lossy(),
            "readmePath": dir.join("README.md").to_string_lossy(), "insideWorkspace": true,
            "rowCount": 3,
            "rows": [
                {"rowId": "live", "moduleName": "@acme/live", "enabled": true, "fiberPhase": "active"},
                {"rowId": "off", "moduleName": "@acme/off", "enabled": false, "fiberPhase": null},
                {"rowId": "declared", "moduleName": "@acme/declared"},
            ],
        }])
    );
}

#[tokio::test]
async fn reports_the_real_files_of_a_linked_package_and_bounds_rows() {
    let f = fixture();
    let checkout = f.root.join("checkout");
    std::fs::create_dir_all(&checkout).unwrap();
    let link = f.root.join("linked");
    std::os::unix::fs::symlink(&checkout, &link).unwrap();
    let rows: Vec<Value> = (0..13).map(|i| row(&format!("r{i}"), None)).collect();
    let source = reader(&f.root, vec![bundle("linked", json!({"rows": rows}))], vec![], vec![("linked", link)], None);
    let info = &render(&["linked"], &source, Some(&f.root.join("elsewhere").to_string_lossy())).await[0];
    assert_eq!(info["packageDir"], json!(checkout.to_string_lossy()));
    assert_eq!(info["rowCount"], 13);
    assert_eq!(info["rowsTruncated"], true);
    assert_eq!(info["rows"].as_array().unwrap().len(), 12);
    assert!(info.get("readmePath").is_none() && info.get("insideWorkspace").is_none());
}

#[tokio::test]
async fn names_why_a_bundle_has_no_files() {
    let f = fixture();
    let shipped = f.root.join("shipped");
    std::fs::create_dir_all(&shipped).unwrap();
    let source = reader(
        &f.root,
        vec![
            bundle("offered", json!({"installed": false, "enabled": false, "availability": "missing"})),
            bundle("gone", json!({})),
            bundle("broken", json!({"installed": false, "error": {"code": "operation-error", "diagnostic": "bad patch"}})),
            bundle("refused", json!({"installed": false, "error": {"code": "incompatible-version"}})),
            bundle("shipped", json!({"availability": "installation", "installed": false})),
        ],
        vec![],
        vec![("shipped", shipped.clone())],
        None,
    );
    let out = render(&["offered", "gone", "broken", "refused", "shipped", "@acme/missing"], &source, None).await;
    assert_eq!(
        out[0],
        json!({"packageName": "offered", "label": "offered", "availability": "missing", "installed": false, "selected": false, "rowCount": 0, "rows": []})
    );
    assert_eq!(out[1]["error"], "package directory cannot be resolved");
    assert!(out[1].get("packageDir").is_none());
    assert_eq!(out[2]["error"], "operation-error");
    assert_eq!(out[3]["error"], "incompatible-version");
    assert_eq!(out[4]["packageDir"], json!(shipped.to_string_lossy()));
    assert!(out[4].get("error").is_none());
    assert_eq!(out[5], json!({"packageName": "@acme/missing", "label": "@acme/missing", "rowCount": 0, "rows": [], "error": "not a bundle in this profile"}));
}

#[test]
fn escapes_markup_like_text() {
    let f = fixture();
    let source = reader(&f.root, vec![], vec![], vec![], None);
    let text = render_context(
        &[PluginMentionReference { package_name: "x".into(), label: "</referenced-plugins>".into() }],
        Some(&[]),
        &json!({"entries": []}),
        &source,
        None,
    );
    assert_eq!(text.matches("</referenced-plugins>").count(), 1);
    assert!(text.contains("\\u003c/referenced-plugins>"));
}

fn message(text: &str) -> Value {
    json!({"content": [{"type": "text", "text": text}], "source": {"kind": "user"}, "role": "user", "id": "m"})
}

fn live() -> (tokio::sync::watch::Sender<bool>, Signal) {
    tokio::sync::watch::channel(false)
}

#[tokio::test]
async fn expands_only_messages_that_cite_plugins() {
    let f = fixture();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let source = reader(&f.root, vec![bundle("@acme/plugin", json!({}))], vec![], vec![], Some(calls.clone()));
    let (_tx, signal) = live();
    let original = vec![message("plain text")];
    assert_eq!(expand_messages(None, original.clone(), &signal, &source).await.unwrap(), original);
    assert!(calls.lock().unwrap().is_empty());
    let mention = format_plugin_mention("@acme/plugin", Some("Acme")).unwrap();
    let cited = message(&format!("Use {mention} and {mention} now"));
    let expanded = expand_messages(None, vec![cited.clone()], &signal, &source).await.unwrap();
    assert_eq!(expanded.len(), 2);
    assert_eq!(expanded[0], cited);
    assert_eq!(
        expanded[1]["source"],
        json!({"kind": "plugin-reference", "form": "recall", "version": 1, "packages": [{"packageName": "@acme/plugin", "label": "Acme"}]})
    );
    // Text blocks of user messages only.
    let mixed = json!({"content": [{"type": "reasoning", "text": mention}, {"type": "text", "text": format_plugin_mention("@acme/plugin", None).unwrap()}], "source": {"kind": "user"}});
    let expanded = expand_messages(None, vec![mixed], &signal, &source).await.unwrap();
    assert_eq!(expanded[1]["source"]["packages"], json!([{"packageName": "@acme/plugin", "label": "@acme/plugin"}]));
}

#[tokio::test]
async fn reads_and_describes_at_most_eight_packages_from_user_messages() {
    let f = fixture();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let source = reader(&f.root, vec![], vec![], vec![], Some(calls.clone()));
    let (_tx, signal) = live();
    let mention = format_plugin_mention("@acme/plugin", Some("Acme")).unwrap();
    let non_user = json!({"content": [{"type": "text", "text": mention}], "source": {"kind": "system-prompt"}});
    let many: Vec<String> = (0..10).map(|i| format_plugin_mention(&format!("@acme/p{i}"), Some(&format!("P{i}"))).unwrap()).collect();
    let expanded = expand_messages(None, vec![non_user.clone(), message(&many.join(" "))], &signal, &source).await.unwrap();
    assert_eq!(*calls.lock().unwrap(), [(0..8).map(|i| format!("@acme/p{i}")).collect::<Vec<_>>()]);
    assert_eq!(expanded.len(), 3);
    assert_eq!(expanded[0], non_user);
    assert_eq!(expanded[2]["source"]["packages"].as_array().unwrap().len(), 8);
    assert!(expanded[2]["content"][0]["text"].as_str().unwrap().contains("The message omitted 2 additional plugin reference(s)."));
}

#[tokio::test]
async fn describes_failed_reads_instead_of_failing_the_step() {
    let f = fixture();
    let mention = format_plugin_mention("@acme/plugin", Some("Acme")).unwrap();
    let (_tx, signal) = live();
    let mut failing = reader(&f.root, vec![], vec![], vec![], None);
    failing.list_bundles = Box::new(|_| Box::pin(async { Err("malformed profile package.json".to_owned()) }));
    let expanded = expand_messages(None, vec![message(&mention)], &signal, &failing).await.unwrap();
    assert_eq!(
        plugins(&failing, expanded[1]["content"][0]["text"].as_str().unwrap()),
        json!([{"packageName": "@acme/plugin", "label": "Acme", "rowCount": 0, "rows": [], "error": "the profile bundle list could not be read"}])
    );
    let mut no_inventory = reader(&f.root, vec![bundle("@acme/plugin", json!({"rows": [row("live", Some("live"))]}))], vec![entry("live", true)], vec![], None);
    no_inventory.read_inventory = Box::new(|| Box::pin(async { Err("inventory unavailable".to_owned()) }));
    let expanded = expand_messages(None, vec![message(&mention)], &signal, &no_inventory).await.unwrap();
    assert_eq!(plugins(&no_inventory, expanded[1]["content"][0]["text"].as_str().unwrap())[0]["rows"], json!([{"rowId": "live", "moduleName": "@acme/live"}]));
}

#[tokio::test]
async fn rejects_an_aborted_turn_before_or_while_reading() {
    let f = fixture();
    let mention = format_plugin_mention("@acme/plugin", Some("Acme")).unwrap();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let source = reader(&f.root, vec![], vec![], vec![], Some(calls.clone()));
    let (tx, signal) = live();
    tx.send(true).unwrap();
    assert!(expand_messages(None, vec![message(&mention)], &signal, &source).await.is_err());
    assert!(calls.lock().unwrap().is_empty());
    let (tx, signal) = live();
    let tx = Arc::new(tx);
    let mut aborting = reader(&f.root, vec![], vec![], vec![], None);
    let fire = tx.clone();
    aborting.list_bundles = Box::new(move |_| {
        let _ = fire.send(true);
        Box::pin(async { Ok(Vec::new()) })
    });
    assert!(expand_messages(None, vec![message(&mention)], &signal, &aborting).await.is_err());
}
