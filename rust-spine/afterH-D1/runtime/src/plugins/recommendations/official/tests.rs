//! catalog-entry.spec.ts and connectors.spec.ts cases over one listing.
use super::*;

fn bundle(name: &str, fields: Value) -> Value {
    let mut out = json!({"name": name, "official": true, "optional": true, "availability": "installation", "installed": false, "enabled": false});
    for (key, value) in fields.as_object().unwrap() {
        out[key] = value.clone();
    }
    out
}

#[test]
fn names_all_seven_apps_for_a_profile_without_connectors() {
    let description = skill_description(&[]);
    assert_eq!(description, crate::plugins::skill::bundled::official_plugins_skill().description);
    assert!(description.contains("; or a task needs Feishu, WeCom, DingTalk, Tencent Meeting, Notion, Tencent Docs or Linear."));
    assert_eq!(description.chars().count(), 498);
}

#[test]
fn names_only_the_apps_whose_connector_a_card_could_offer() {
    let enabled = bundle("@deepseek-ai/dsh-feishu", json!({"installed": true, "availability": "profile", "enabled": true}));
    let broken = bundle("@deepseek-ai/dsh-wecom", json!({"installed": true, "availability": "profile", "error": {"code": "not-bundle"}}));
    let off = bundle("@deepseek-ai/dsh-dingtalk", json!({"installed": true, "availability": "profile"}));
    let description = skill_description(&[enabled, broken, off]);
    assert!(description.contains("; or a task needs DingTalk, Tencent Meeting, Notion, Tencent Docs or Linear."), "{description}");
    let all: Vec<Value> = OFFICIAL_CONNECTOR_CATALOG
        .iter()
        .map(|c| bundle(package_name(c), json!({"installed": true, "availability": "profile", "enabled": true})))
        .collect();
    assert!(!skill_description(&all).contains("or a task needs"));
}

#[test]
fn classifies_targets() {
    let optional = bundle("opt", json!({}));
    let not_optional = bundle("other", json!({"optional": false}));
    let read_only = bundle("ro", json!({"readOnlyReason": "management-required"}));
    let bundles = vec![optional.clone(), not_optional, read_only];
    assert_eq!(target_of(&bundles, "opt"), Some(Target::Enable { bundle: optional, connector: None }));
    assert_eq!(target_of(&bundles, "other"), None);
    assert_eq!(target_of(&bundles, "ro"), None);
    assert!(matches!(target_of(&bundles, "@deepseek-ai/dsh-feishu"), Some(Target::Install { .. })));
}

#[test]
fn appends_every_offerable_connector_to_the_catalog() {
    let content = skill_catalog(&[bundle("opt", json!({"meta": {"title": {"en": "Opt"}, "description": {"en": "D"}}}))]);
    let catalog: Value = serde_json::from_str(content.rsplit("## Official plugins\n\n").next().unwrap()).unwrap();
    let catalog = catalog.as_array().unwrap();
    assert_eq!(catalog[0], json!({"name": "opt", "title": "Opt", "description": "D", "enabled": false}));
    assert_eq!(catalog.len(), 8);
    assert_eq!(catalog[1]["name"], "@deepseek-ai/dsh-feishu");
    assert_eq!(catalog[1]["installed"], false);
    assert_eq!(catalog[1]["enabled"], false);
    assert!(content.starts_with(crate::plugins::skill::bundled::OFFICIAL_PLUGINS_POLICY));
}

#[test]
fn validates_card_details() {
    assert_eq!(validate_details(&json!({"name": "  x "})), Some(json!({"name": "x"})));
    assert_eq!(validate_details(&json!({"name": "  "})), None);
    assert_eq!(validate_details(&json!({})), None);
}
