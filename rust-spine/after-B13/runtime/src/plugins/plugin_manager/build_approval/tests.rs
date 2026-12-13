//! build-approval.spec.ts.
use super::*;
use serde_json::{json, Value};
use std::fs;

fn fixture(text: Option<&str>) -> (tempfile::TempDir, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let filename = dir.path().join("pnpm-workspace.yaml");
    if let Some(text) = text {
        fs::write(&filename, text).unwrap();
    }
    (dir, filename)
}

fn parsed(path: &Path) -> Value {
    crate::profile_yaml::document(&fs::read_to_string(path).unwrap()).unwrap()
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn approves_only_named_pending_packages_and_preserves_the_rest() {
    let (dir, filename) = fixture(Some("# profile settings\nother: &unrelated value\ncopy: *unrelated\nnodeLinker: hoisted\nallowBuilds:\n  native: set this to true or false\n  \"@scope/other\": set this to true or false\n  trusted: true\n  denied: false\n  \"@scope/*\": set this to true or false\n"));
    assert_eq!(record_pending_builds(dir.path(), "").unwrap(), names(&["native", "@scope/other"]));
    approve_builds(dir.path(), &names(&["native"])).unwrap();
    let text = fs::read_to_string(&filename).unwrap();
    assert!(text.contains("# profile settings"), "{text}");
    let value = parsed(&filename);
    assert_eq!(value["nodeLinker"], "hoisted");
    assert_eq!(value["allowBuilds"]["native"], true);
    assert_eq!(value["allowBuilds"]["trusted"], true);
    assert_eq!(value["allowBuilds"]["denied"], false);
    assert_eq!(record_pending_builds(dir.path(), "").unwrap(), names(&["@scope/other"]));
}

#[test]
fn rejects_an_unlisted_approval_atomically() {
    for name in ["missing", "denied", "*", "--all"] {
        let original = "allowBuilds:\n  native: set this to true or false\n  denied: false\n";
        let (dir, filename) = fixture(Some(original));
        assert_eq!(approve_builds(dir.path(), &names(&["native", name])).unwrap_err().message(), "stale-approval");
        assert_eq!(fs::read_to_string(&filename).unwrap(), original);
    }
}

#[test]
fn preserves_file_dependency_selectors_verbatim() {
    let name = "@scope/addon@file:../local addon";
    let (dir, filename) = fixture(Some(&format!("allowBuilds:\n  '{name}': set this to true or false\n")));
    assert_eq!(record_pending_builds(dir.path(), "").unwrap(), names(&[name]));
    approve_builds(dir.path(), &names(&[name])).unwrap();
    assert_eq!(parsed(&filename), json!({"allowBuilds": {name: true}}));
}

#[test]
fn no_pending_approval_without_placeholders() {
    for text in [None, Some("{}\n"), Some("nodeLinker: hoisted\n"), Some("allowBuilds: {}\n")] {
        let (dir, _) = fixture(text);
        assert!(record_pending_builds(dir.path(), "").unwrap().is_empty(), "{text:?}");
        approve_builds(dir.path(), &[]).unwrap();
    }
}

#[test]
fn rejects_malformed_settings_without_rewriting_them() {
    for text in ["[", "[]\n", "allowBuilds: false\n"] {
        let (dir, filename) = fixture(Some(text));
        assert!(record_pending_builds(dir.path(), "").is_err(), "{text}");
        assert!(approve_builds(dir.path(), &names(&["native"])).is_err(), "{text}");
        assert_eq!(fs::read_to_string(&filename).unwrap(), text);
    }
}

#[test]
fn reports_unreadable_settings() {
    let (dir, filename) = fixture(None);
    fs::create_dir(&filename).unwrap();
    assert!(record_pending_builds(dir.path(), "").is_err());
}

#[test]
fn rejects_shared_yaml_nodes() {
    for original in [
        "allowBuilds:\n  native: &pending set this to true or false\n  other: *pending\n",
        "allowBuilds: &builds\n  native: set this to true or false\nshared: *builds\n",
        "shared: &pending set this to true or false\nallowBuilds:\n  native: *pending\n",
    ] {
        let (dir, filename) = fixture(Some(original));
        assert!(approve_builds(dir.path(), &names(&["native"])).is_err(), "{original}");
        assert_eq!(fs::read_to_string(&filename).unwrap(), original);
    }
}

#[test]
fn records_ignored_build_scripts_a_run_reported() {
    let (dir, filename) = fixture(Some("# profile settings\nnodeLinker: hoisted\n"));
    let output = [
        "Progress: resolved 2, reused 2, downloaded 0, added 2, done",
        "[ERR_PNPM_IGNORED_BUILDS] Ignored build scripts: native@1.0.0, @scope/other@file:../other, @scope/*",
        "",
        "Run \"pnpm approve-builds\" to pick which dependencies should be allowed to run scripts.",
    ]
    .join("\n");
    let expected = names(&["native@1.0.0", "@scope/other@file:../other"]);
    assert_eq!(record_pending_builds(dir.path(), &output).unwrap(), expected);
    let text = fs::read_to_string(&filename).unwrap();
    assert!(text.contains("# profile settings"), "{text}");
    let value = parsed(&filename);
    assert_eq!(value["nodeLinker"], "hoisted");
    assert_eq!(value["allowBuilds"]["native@1.0.0"], UNDECIDED_BUILD);
    assert_eq!(value["allowBuilds"]["@scope/other@file:../other"], UNDECIDED_BUILD);
    assert_eq!(record_pending_builds(dir.path(), &output).unwrap(), expected);
    approve_builds(dir.path(), &names(&["native@1.0.0"])).unwrap();
    assert_eq!(parsed(&filename)["allowBuilds"]["native@1.0.0"], true);
}

fn git_prepare_refusal(key: &str, eol: &str) -> String {
    [
        "[ERR_PNPM_GIT_DEP_PREPARE_NOT_ALLOWED] Failed to prepare git-hosted package fetched from \"https://example.com/sidechat.git\": The git-hosted package \"@scope/sidechat@0.2.0\" needs to execute build scripts but is not in the \"allowBuilds\" allowlist.",
        "",
        "Add the package to \"allowBuilds\" in your project's pnpm-workspace.yaml to allow it to run scripts. For example:",
        "allowBuilds:",
        &format!("  {key}: true"),
        "",
    ]
    .join(eol)
}

#[test]
fn records_the_key_pnpm_suggests_for_a_refused_git_package() {
    for (key, eol) in [
        ("@scope/sidechat@git+https://example.com/sidechat.git#244b67419a80844f5fb1fd7971109b9c19a20b76", "\n"),
        ("@scope/sidechat@git+https://example.com/sidechat.git#244b67419a80844f5fb1fd7971109b9c19a20b76", "\r\n"),
        ("@scope/sidechat@git+file:///repo#244b67419a80844f5fb1fd7971109b9c19a20b76&path:plugin folder", "\n"),
        ("@scope/sidechat@git+ssh://git@example.com/sidechat.git#244b67419a80844f5fb1fd7971109b9c19a20b76", "\n"),
    ] {
        let (dir, filename) = fixture(None);
        assert_eq!(record_pending_builds(dir.path(), &git_prepare_refusal(key, eol)).unwrap(), names(&[key]), "{eol:?}");
        approve_builds(dir.path(), &names(&[key])).unwrap();
        assert_eq!(parsed(&filename)["allowBuilds"][key], true, "{key}");
    }
}

#[test]
fn does_not_record_a_git_key_carrying_a_credential() {
    for key in [
        "@scope/sidechat@git+https://user:token@example.com/sidechat.git#244b67419a80844f5fb1fd7971109b9c19a20b76",
        "@scope/sidechat@git+http://token@example.com/sidechat.git#244b67419a80844f5fb1fd7971109b9c19a20b76",
        "@scope/sidechat@git+ssh://git:secret@example.com/sidechat.git#244b67419a80844f5fb1fd7971109b9c19a20b76",
    ] {
        let (dir, filename) = fixture(None);
        assert!(record_pending_builds(dir.path(), &git_prepare_refusal(key, "\n")).unwrap().is_empty());
        assert!(record_pending_builds(dir.path(), &format!("[ERR_PNPM_IGNORED_BUILDS] Ignored build scripts: {key}\n")).unwrap().is_empty());
        assert!(!filename.exists());
    }
}

#[test]
fn leaves_settings_untouched_without_new_names() {
    for output in [
        "Progress: resolved 1, reused 1, downloaded 0, added 1, done\n",
        "[ERR_PNPM_IGNORED_BUILDS] Ignored build scripts: \n",
        "[ERR_PNPM_IGNORED_BUILDS] Ignored build scripts: @scope/*, native@?\n",
    ] {
        let original = "allowBuilds:\n  decided: true\n";
        let (dir, filename) = fixture(Some(original));
        assert!(record_pending_builds(dir.path(), output).unwrap().is_empty());
        assert_eq!(fs::read_to_string(&filename).unwrap(), original);
    }
}

#[test]
fn preserves_keys_that_are_not_package_names() {
    let (dir, filename) = fixture(Some("allowBuilds:\n  1: true\n"));
    assert_eq!(
        record_pending_builds(dir.path(), "[ERR_PNPM_IGNORED_BUILDS] Ignored build scripts: native@1.0.0\n").unwrap(),
        names(&["native@1.0.0"])
    );
    let text = fs::read_to_string(&filename).unwrap();
    assert!(text.contains("1: true"), "{text}");
    assert_eq!(parsed(&filename)["allowBuilds"]["native@1.0.0"], UNDECIDED_BUILD);
}
