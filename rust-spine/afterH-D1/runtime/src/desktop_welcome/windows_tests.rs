use super::{contract, credentials::Store};
use serde_json::json;
use std::fs;

fn grant(issuer: &str) -> String {
    json!({
        "version": 1,
        "refs": {"KEEP": "opaque-fixture"},
        "records": {
            (contract::ACCOUNT_KEY): {"kind":"grant","payload":{"version":1,"issuer":issuer,"token":"test-only"}},
            "other/owner": {"kind":"api-key","key":"unrelated-fixture"}
        }
    })
    .to_string()
}

#[test]
fn changed_issuer_cleanup_rechecks_the_current_grant_under_the_shared_write_lock() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join(contract::FILENAME);
    fs::write(&path, grant("https://former.example")).unwrap();
    let store = Store::mount(&json!({"watch":false}), home.path()).unwrap();
    let current = grant("https://current.example");
    fs::write(&path, &current).unwrap();
    store.init_account("https://current.example").unwrap();
    assert!(store.account_stored().unwrap());
    assert_eq!(fs::read_to_string(path).unwrap(), current);
}

#[test]
fn changed_issuer_cleanup_refuses_a_malformed_replacement_without_rewriting() {
    let home = tempfile::tempdir().unwrap();
    let path = home.path().join(contract::FILENAME);
    fs::write(&path, grant("https://former.example")).unwrap();
    let store = Store::mount(&json!({"watch":false}), home.path()).unwrap();
    let changed = "version: 1\nrefs: [invalid]\n";
    fs::write(&path, changed).unwrap();
    assert!(store.init_account("https://current.example").is_err());
    assert_eq!(fs::read_to_string(path).unwrap(), changed);
}

#[test]
fn relative_store_config_uses_the_desktop_child_project_directory() {
    let home = tempfile::tempdir().unwrap();
    let project = crate::desktop_ownership::DesktopPaths::from_home(home.path()).profile;
    fs::create_dir_all(project.join("custom")).unwrap();
    let fixture = grant("https://current.example");
    fs::write(project.join("custom/credentials.yaml"), &fixture).unwrap();
    fs::write(project.join("custom").join(contract::FILENAME), &fixture).unwrap();
    for config in [
        json!({"path":"custom/credentials.yaml"}),
        json!({"dshHome":"custom"}),
    ] {
        let store = Store::mount(&config, home.path()).unwrap();
        assert!(store.account_stored().unwrap());
    }
}
