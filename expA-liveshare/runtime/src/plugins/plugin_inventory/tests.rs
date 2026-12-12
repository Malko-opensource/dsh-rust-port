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
        read_plugin_inventory(&ctx),
        json!({"entries": [
            {"entryId": "include:a", "moduleName": "pkg-a", "enabled": true, "fiberPhase": "active"},
            {"entryId": "include:b", "moduleName": "pkg-b", "enabled": false, "fiberPhase": null},
            {"entryId": "include:c", "moduleName": "pkg-c", "enabled": true, "fiberPhase": "failed", "diagnostic": "boom"},
        ]})
    );
    ctx.provide("pluginManager", Arc::new(()), None).unwrap();
    assert_eq!(read_plugin_inventory(&ctx)["managementAvailable"], true);
}

#[test]
fn lists_nothing_without_an_entry_source() {
    assert_eq!(read_plugin_inventory(&root()), json!({"entries": []}));
}
