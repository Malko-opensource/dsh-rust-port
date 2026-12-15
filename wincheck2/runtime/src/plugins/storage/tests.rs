//! Cases of packages/storage/storage (registry), storage-domain (open's
//! route, already-open, release) and the three packages on a plugin-host
//! root. Error texts are the original's (registry.ts, index.ts).
use super::*;
use crate::plugin_host::fiber::FiberState;
use crate::plugin_host::loader::Catalog;
use crate::plugin_host::{Root, RootFacts};
use serde_json::json;
use std::collections::HashMap;

fn json_backend(root: &std::path::Path) -> Arc<StorageBackend> {
    Arc::new(StorageBackend::Json { root: root.into() })
}

#[test]
fn the_registry_refuses_duplicates_names_what_it_has_and_unregisters_only_its_own() {
    let hub = Arc::new(Storage::default());
    let missing = hub.backend("json").unwrap_err();
    assert_eq!((missing.code, missing.message.as_str()), ("backend-not-found", "storage backend 'json' is not registered (registered: none)"));
    let first = json_backend("/a".as_ref());
    let unregister = hub.register("json", first.clone()).ok().unwrap();
    let duplicate = hub.register("json", json_backend("/b".as_ref())).err().unwrap();
    assert_eq!((duplicate.code, duplicate.message.as_str()), ("duplicate-backend", "storage backend 'json' is already registered"));
    let _other = hub.register("memory", json_backend("/m".as_ref())).ok().unwrap();
    assert_eq!(hub.backend_names(), ["json", "memory"]);
    assert_eq!(hub.backend("sqlite").unwrap_err().message, "storage backend 'sqlite' is not registered (registered: json, memory)");
    assert!(Arc::ptr_eq(&hub.backend("json").unwrap(), &first));
    unregister();
    // A successor's registration survives a stale disposer of its name.
    let successor = json_backend("/c".as_ref());
    let stale = hub.register("json", successor.clone()).ok().unwrap();
    drop(stale);
    assert!(Arc::ptr_eq(&hub.backend("json").unwrap(), &successor));
}

#[test]
fn the_domain_form_mounts_once() {
    let hub = Arc::new(Storage::default());
    let unmount = hub.mount("domain").ok().unwrap();
    assert!(hub.has_form("domain"));
    let twice = hub.mount("domain").err().unwrap();
    assert_eq!((twice.code, twice.message.as_str()), ("duplicate-mount", "storage form 'domain' is already mounted"));
    unmount();
    assert!(!hub.has_form("domain"));
}

#[test]
fn open_routes_reserves_the_name_and_releases_it_on_close_or_failure() {
    let dir = tempfile::tempdir().unwrap();
    let hub = Arc::new(Storage::default());
    let (json_root, other_root) = (dir.path().join("json"), dir.path().join("other"));
    let _json = hub.register("json", json_backend(&json_root)).ok().unwrap();
    let config = DomainConfig::parse(&json!({"backend": "json", "routes": {"routed": "other", "missing": "sqlite"}})).unwrap();
    let facility = DomainFacility::new(hub.clone(), config);
    assert_eq!((facility.route("schedule"), facility.route("routed")), ("json", "other"));

    let schedule = facility.open("schedule").unwrap();
    assert!(matches!(schedule.storage(), DomainStorage::Json(root) if root == &json_root));
    assert!(json_root.is_dir());
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&json_root).unwrap().permissions().mode() & 0o777, 0o700);
    }
    let again = facility.open("schedule").err().unwrap();
    assert_eq!((again.code, again.message.as_str()), ("already-open", "domain 'schedule' is already open"));
    schedule.close();
    let reopened = facility.open("schedule").unwrap();
    drop(reopened);
    assert!(!facility.is_open("schedule"));

    // A failing open leaves the name free: the route's backend appears later.
    let failed = facility.open("routed").err().unwrap();
    assert_eq!((failed.code, failed.message.as_str()), ("backend-not-found", "storage backend 'other' is not registered (registered: json)"));
    assert!(!facility.is_open("routed"));
    let _other = hub.register("other", json_backend(&other_root)).ok().unwrap();
    let routed = facility.open("routed").unwrap();
    assert!(matches!(routed.storage(), DomainStorage::Json(root) if root == &other_root));
    assert_eq!(facility.open("missing").err().map(|error| error.code), Some("backend-not-found"));
}

#[test]
fn the_config_requires_a_backend() {
    assert!(DomainConfig::parse(&json!({})).is_err());
    assert_eq!(DomainConfig::parse(&json!({"backend": "json"})).unwrap().routes, BTreeMap::new());
}

fn root(home: &std::path::Path) -> Context {
    Root::new(RootFacts {
        home: home.into(),
        cwd: "/".into(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

#[tokio::test]
async fn the_packages_provide_storage_domain_once_every_routed_backend_is_present() {
    let home = tempfile::tempdir().unwrap();
    let ctx = root(home.path());
    let mount = |name: &str, config: Value| {
        let plugin = crate::plugins::NativeCatalog.resolve(&ctx, name).unwrap();
        ctx.plugin(plugin, config, Default::default()).unwrap()
    };
    // The domain form waits for the hub, then for every backend it routes to.
    let domain = mount(DOMAIN_PACKAGE, json!({"backend": "json"}));
    assert_ne!(domain.state(), FiberState::Active);
    mount(STORAGE_PACKAGE, json!({}));
    assert_eq!(domain.state(), FiberState::Active, "{:?}", domain.error());
    assert!(ctx.get::<DomainFacility>(DOMAIN_SERVICE).is_none());
    let root_dir = home.path().join("storages");
    let json = mount(JSON_PACKAGE, json!({"root": root_dir.to_string_lossy()}));
    assert_eq!(json.state(), FiberState::Active, "{:?}", json.error());
    let facility = ctx.get::<DomainFacility>(DOMAIN_SERVICE).expect("storageDomain");
    let storage = ctx.get::<Storage>(STORAGE_SERVICE).unwrap();
    assert!(storage.has_form("domain"));
    assert_eq!(storage.backend_names(), ["json"]);
    assert_eq!(*ctx.get::<StorageBackend>(&backend_service_key("json")).unwrap(), StorageBackend::Json { root: root_dir.clone() });
    let opened = facility.open("schedule").unwrap();
    assert!(matches!(opened.storage(), DomainStorage::Json(root) if root == &root_dir));
    drop(opened);

    // Unloading the backend withdraws the facility and its registration.
    json.stop(&ctx);
    assert!(ctx.get::<DomainFacility>(DOMAIN_SERVICE).is_none());
    assert!(storage.backend_names().is_empty());
    assert!(!storage.has_form("domain"));

    // A route to a backend nobody registers leaves the facility pending.
    let pending = tempfile::tempdir().unwrap();
    let other = root(pending.path());
    for (name, config) in [
        (STORAGE_PACKAGE, json!({})),
        (JSON_PACKAGE, json!({"root": pending.path().join("s").to_string_lossy()})),
        (DOMAIN_PACKAGE, json!({"backend": "json", "routes": {"session_projcache": "sqlite"}})),
    ] {
        let plugin = crate::plugins::NativeCatalog.resolve(&other, name).unwrap();
        other.plugin(plugin, config, Default::default()).unwrap();
    }
    assert!(other.get::<DomainFacility>(DOMAIN_SERVICE).is_none());
}
