//! patch.spec.ts.
use super::*;
use serde_json::json;
use std::fs;

struct Fixture {
    _home: tempfile::TempDir,
    profile: ProfileFacts,
}

/// A profile whose patch file holds `text` and whose one selected bundle inserts `rows`.
fn fixture(text: Option<&str>, rows: Value) -> Fixture {
    let home = tempfile::tempdir().unwrap();
    let dir = home.path().join("profile");
    fs::create_dir_all(dir.join("node_modules/bundle")).unwrap();
    fs::write(dir.join("package.json"), r#"{"name":"dsh-profile-test","private":true,"dependencies":{},"dsh":{"profile":{"bundles":["bundle"]}}}"#).unwrap();
    fs::write(
        dir.join("node_modules/bundle/package.json"),
        r#"{"name":"bundle","version":"1.0.0","dsh":{"bundle":{"patch":"./cordis.patch.yml"}}}"#,
    )
    .unwrap();
    fs::write(dir.join("node_modules/bundle/cordis.patch.yml"), json!([{"insert": rows}]).to_string()).unwrap();
    let patch_path = dir.join("cordis.patch.yml");
    if let Some(text) = text {
        fs::write(&patch_path, text).unwrap();
    }
    let profile = ProfileFacts {
        name: "test".into(),
        dir,
        patch_path,
        started_bundles: vec!["bundle".into()],
        cwd: home.path().to_string_lossy().into_owned(),
        home: home.path().into(),
        ..Default::default()
    };
    Fixture { _home: home, profile }
}

impl Fixture {
    fn write(&self, enabled: bool) -> bool {
        write_plugin_enabled(&self.profile, "tool", "package", enabled).unwrap()
    }
    fn text(&self) -> String {
        fs::read_to_string(&self.profile.patch_path).unwrap()
    }
    fn patches(&self) -> Value {
        Value::Array(profile::read_patch_file(&self.profile.patch_path).unwrap().into_iter().map(Value::Object).collect())
    }
}

fn tool() -> Value {
    json!([{"id": "tool", "name": "package"}])
}

#[test]
fn preserves_comments_expressions_and_the_last_override() {
    let f = fixture(Some("# personal configuration\n- id: tool\n  config:\n    value: !!js process.platform\n- id: tool\n  disabled: false # availability\n"), json!([]));
    assert!(f.write(false));
    let text = f.text();
    assert!(text.contains("# personal configuration"), "{text}");
    assert!(text.contains("!!js process.platform"), "{text}");
    assert!(text.contains("# availability"), "{text}");
    assert_eq!(f.patches(), json!([{"id": "tool", "config": {"value": {"__jsExpr": "process.platform"}}}, {"id": "tool", "disabled": true}]));
    assert!(!f.write(false));
    assert_eq!(f.text(), text);
    assert!(f.write(true));
}

#[test]
fn creates_a_missing_file_and_appends_after_insertions() {
    let f = fixture(None, json!([]));
    f.write(false);
    assert_eq!(f.patches(), json!([{"id": "tool", "disabled": true}]));
    fs::write(&f.profile.patch_path, "- insert:\n    - id: tool\n      name: package\n").unwrap();
    f.write(false);
    assert_eq!(f.patches(), json!([{"insert": [{"id": "tool", "name": "package"}]}, {"id": "tool", "disabled": true}]));
}

#[test]
fn refuses_malformed_documents_without_overwriting() {
    for text in ["- id: [broken", "mapping: true\n"] {
        let f = fixture(Some(text), json!([]));
        assert!(write_plugin_enabled(&f.profile, "tool", "package", true).is_err(), "{text}");
        assert_eq!(f.text(), text);
    }
}

#[test]
fn retains_name_asserting_overrides_and_appends_a_switch() {
    let f = fixture(Some("- id: tool\n  name: another-package\n  disabled: false\n"), json!([]));
    f.write(false);
    assert_eq!(f.patches(), json!([{"id": "tool", "name": "another-package", "disabled": false}, {"id": "tool", "disabled": true}]));
    assert!(!f.write(false));
}

#[test]
fn reports_read_failures_of_a_directory() {
    let f = fixture(None, json!([]));
    fs::create_dir(&f.profile.patch_path).unwrap();
    assert!(write_plugin_enabled(&f.profile, "tool", "package", true).is_err());
}

#[test]
fn updates_the_last_matching_named_override() {
    let f = fixture(
        Some("- id: tool\n  disabled: true\n- id: tool\n  name: package\n  config:\n    value: !!js process.platform\n  disabled: true # availability\n- id: tool\n  name: another-package\n  disabled: true\n"),
        json!([]),
    );
    assert!(f.write(true));
    let text = f.text();
    assert!(text.contains("!!js process.platform"), "{text}");
    assert!(text.contains("# availability"), "{text}");
    assert_eq!(
        f.patches(),
        json!([
            {"id": "tool", "disabled": true},
            {"id": "tool", "name": "package", "config": {"value": {"__jsExpr": "process.platform"}}, "disabled": false},
            {"id": "tool", "name": "another-package", "disabled": true},
        ])
    );
    assert!(!f.write(true));
    assert_eq!(f.text(), text);
    assert!(f.write(false));
    assert_eq!(f.patches().as_array().unwrap().len(), 3);
}

#[test]
fn removes_or_omits_a_switch_that_restates_the_bundle_layers() {
    let f = fixture(Some("# personal configuration\n- id: other\n  disabled: true\n- id: tool\n  disabled: true\n"), tool());
    assert!(f.write(true));
    assert_eq!(f.text(), "# personal configuration\n- id: other\n  disabled: true\n");
    assert!(!f.write(true));
    assert_eq!(f.text(), "# personal configuration\n- id: other\n  disabled: true\n");
    assert!(f.write(false));
    assert_eq!(f.patches(), json!([{"id": "other", "disabled": true}, {"id": "tool", "disabled": true}]));
}

#[test]
fn keeps_a_switch_with_other_settings_or_differing_from_the_layers() {
    let f = fixture(Some("- id: tool\n  config: { value: 1 }\n  disabled: true\n"), tool());
    assert!(f.write(true));
    assert_eq!(f.patches(), json!([{"id": "tool", "config": {"value": 1}, "disabled": false}]));
    let plain = fixture(Some("- id: tool\n  disabled: true\n"), json!([{"id": "tool", "name": "package", "disabled": true}]));
    assert!(plain.write(true));
    assert_eq!(plain.patches(), json!([{"id": "tool", "disabled": false}]));
}

#[test]
fn moves_the_comment_of_a_removed_switch() {
    let cases = [
        ("# header\n- id: tool\n  disabled: false\n# other\n- id: other\n  disabled: true\n", "# header\n# other\n- id: other\n  disabled: true\n"),
        ("# header\n- id: tool\n  disabled: true\n- id: other\n  disabled: true\n", "# header\n- id: other\n  disabled: true\n"),
        ("# header\n- id: tool\n  disabled: true\n", "# header\n[]\n"),
        ("- id: other\n  disabled: true\n# about tool\n- id: tool\n  disabled: true\n", "- id: other\n  disabled: true\n\n# about tool\n"),
        ("- id: other\n  disabled: true\n# about tool\n- id: tool\n  disabled: true\n# tail\n", "- id: other\n  disabled: true\n\n# about tool\n# tail\n"),
        ("# header\n- id: tool\n  disabled: true\n# tail\n", "# header\n[]\n\n# tail\n"),
    ];
    for (text, expected) in cases {
        let f = fixture(Some(text), tool());
        assert!(f.write(true), "{text}");
        assert_eq!(f.text(), expected, "{text}");
    }
    let trailing = fixture(Some("- id: tool\n  disabled: true # removed\n# tail\n"), tool());
    assert!(trailing.write(true));
    assert_eq!(trailing.patches(), json!([]));
    assert!(trailing.text().contains("# tail"));
}

#[test]
fn insertions_in_the_profile_patch_are_inherited_composition() {
    let f = fixture(Some("- insert:\n    - id: tool\n      name: package\n"), json!([]));
    assert!(!f.write(true));
    assert_eq!(f.patches(), json!([{"insert": [{"id": "tool", "name": "package"}]}]));
}

#[test]
fn keeps_a_switch_whose_anchor_or_alias_others_reference() {
    for (text, config) in [
        ("- id: &plugin tool\n  disabled: true\n- id: other\n  config: { target: *plugin }\n", json!({"target": "tool"})),
        ("- &plugin { id: tool, disabled: true }\n- id: other\n  config: { target: *plugin }\n", json!({"target": {"id": "tool", "disabled": false}})),
    ] {
        let f = fixture(Some(text), tool());
        assert!(f.write(true), "{text}");
        assert_eq!(f.patches(), json!([{"id": "tool", "disabled": false}, {"id": "other", "config": config}]), "{text}");
    }
    let f = fixture(Some("- id: other\n  config: { flag: &flag true }\n- id: tool\n  disabled: *flag\n"), tool());
    assert!(f.write(true));
    assert_eq!(f.patches(), json!([{"id": "other", "config": {"flag": true}}, {"id": "tool", "disabled": false}]));
}
