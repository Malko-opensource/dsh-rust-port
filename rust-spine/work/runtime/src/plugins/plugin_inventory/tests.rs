//! inventory.spec.ts cases that do not need the agent-preset roster.
use super::*;
use crate::plugin_host::{Root, RootFacts};

pub(crate) fn root() -> Context {
    Root::new(RootFacts {
        home: std::env::temp_dir(),
        cwd: "/".into(),
        env: Default::default(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

pub(crate) struct Fixed(pub Vec<LoaderEntry>);
impl LoaderEntries for Fixed {
    fn entries(&self) -> Vec<LoaderEntry> {
        self.0.clone()
    }
}

pub(crate) fn entry(id: &str, options: Value, enabled: bool, fiber: Option<EntryFiber>) -> LoaderEntry {
    LoaderEntry { id: id.into(), options, enabled, fiber, base_url: None, tree_entry_id: Some("include".into()) }
}

#[test]
fn lists_non_group_entries_with_phase_and_diagnostic() {
    let ctx = root();
    let failed = EntryFiber { uid: Some(3), phase: Some("failed"), error: Some("boom".into()) };
    let active = EntryFiber { uid: Some(4), phase: Some("active"), error: None };
    ctx.provide(
        LOADER_ENTRIES,
        Arc::new(LoaderEntriesService(Arc::new(Fixed(vec![
            entry("include:g", json!({"id": "g", "group": true}), true, None),
            entry("include:a", json!({"id": "a", "name": "pkg-a"}), true, Some(active)),
            entry("include:b", json!({"id": "b", "name": "pkg-b", "disabled": true}), false, None),
            entry("include:c", json!({"id": "c", "name": "pkg-c"}), true, Some(failed)),
        ])))),
        None,
    )
    .unwrap();
    assert_eq!(
        read_entries(&ctx),
        json!({"entries": [
            {"entryId": "include:a", "moduleName": "pkg-a", "enabled": true, "fiberPhase": "active"},
            {"entryId": "include:b", "moduleName": "pkg-b", "enabled": false, "fiberPhase": null},
            {"entryId": "include:c", "moduleName": "pkg-c", "enabled": true, "fiberPhase": "failed", "diagnostic": "boom"},
        ]})
    );
    ctx.provide("pluginManager", Arc::new(()), None).unwrap();
    assert_eq!(read_entries(&ctx)["managementAvailable"], true);
}

#[test]
fn lists_nothing_without_an_entry_source() {
    assert_eq!(read_entries(&root()), json!({"entries": []}));
}

struct Presets;
impl CompositionInventory for Presets {
    fn composition_inventory(&self) -> crate::plugin_host::BoxFuture<'static, Result<Vec<Value>, String>> {
        Box::pin(async {
            Ok(vec![
                json!({"id": "local", "isDefault": true, "rows": [
                    {"entryId": "feature", "moduleName": "local-plugin/feature", "enabled": false},
                    {"entryId": null, "moduleName": "local-plugin/private", "enabled": "conditional", "condition": "x", "fiberState": 2},
                    {"entryId": "gone", "moduleName": "m", "enabled": true, "fiberState": 4},
                ]}),
                json!({"id": "broken", "isDefault": false, "broken": "no", "rows": []}),
            ])
        })
    }
}

#[tokio::test]
async fn carries_each_preset_composition_with_its_fiber_phases() {
    let ctx = root();
    assert_eq!(read_plugin_inventory(&ctx).await.unwrap(), json!({"entries": []}));
    ctx.provide("agentPresets", Arc::new(AgentPresetsInventory(Arc::new(Presets))), None).unwrap();
    ctx.provide("pluginManager", Arc::new(()), None).unwrap();
    assert_eq!(
        read_plugin_inventory(&ctx).await.unwrap(),
        json!({"entries": [], "agentPresets": [
            {"id": "local", "isDefault": true, "rows": [
                {"entryId": "feature", "moduleName": "local-plugin/feature", "enabled": false, "fiberPhase": null},
                {"entryId": null, "moduleName": "local-plugin/private", "enabled": "conditional", "condition": "x", "fiberPhase": "active"},
                {"entryId": "gone", "moduleName": "m", "enabled": true, "fiberPhase": null},
            ]},
            {"id": "broken", "isDefault": false, "broken": "no", "rows": []},
        ], "managementAvailable": true})
    );
}

#[tokio::test]
async fn reads_the_live_loader_entries_including_disabled_rows() {
    use crate::plugin_host::fiber::Plugin;
    use crate::plugin_host::loader::{Catalog, LiveLoader};
    struct Probe;
    impl Plugin for Probe {
        fn name(&self) -> &str {
            "probe"
        }
        fn apply(&self, _ctx: &Context, _config: Value) -> Result<(), String> {
            Ok(())
        }
    }
    struct Failing;
    impl Plugin for Failing {
        fn name(&self) -> &str {
            "failing"
        }
        fn apply(&self, _ctx: &Context, _config: Value) -> Result<(), String> {
            Err("boom".into())
        }
    }
    struct Probes;
    impl Catalog for Probes {
        fn resolve(&self, _ctx: &Context, name: &str) -> Result<Arc<dyn Plugin>, String> {
            match name {
                "probe" => Ok(Arc::new(Probe)),
                "failing" => Ok(Arc::new(Failing)),
                other => Err(format!("unknown {other}")),
            }
        }
    }
    let ctx = root();
    let rows = vec![
        json!({"id": "a", "name": "probe"}),
        json!({"id": "off", "name": "probe", "disabled": true}),
        json!({"id": "g", "group": true, "config": [{"id": "c", "name": "probe"}]}),
        json!({"id": "bad", "name": "failing"}),
    ];
    let (loader, _) = LiveLoader::mount(&ctx, &rows, Arc::new(Probes), None);
    ctx.provide(LIVE_LOADER, loader, None).unwrap();
    let entries = loader_entries(&ctx);
    let ids: Vec<(&str, Option<&str>)> = entries.iter().map(|e| (e.id.as_str(), e.tree_entry_id.as_deref())).collect();
    assert_eq!(ids, [("include:a", Some("include")), ("include:off", Some("include")), ("include:g", Some("include")), ("include:c", Some("include:g")), ("include:bad", Some("include"))]);
    let snapshot = read_entries(&ctx);
    let listed: Vec<(Value, Value, Value)> = snapshot["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| (e["entryId"].clone(), e["enabled"].clone(), e["fiberPhase"].clone()))
        .collect();
    assert_eq!(
        listed,
        [
            (json!("include:a"), json!(true), json!("active")),
            (json!("include:off"), json!(false), Value::Null),
            (json!("include:c"), json!(true), json!("active")),
            (json!("include:bad"), json!(true), json!("failed")),
        ]
    );
    let bad = &snapshot["entries"][3];
    assert!(bad["diagnostic"].as_str().unwrap().contains("boom"), "{bad}");
    assert!(entries[0].fiber.as_ref().unwrap().uid.is_some());
}
