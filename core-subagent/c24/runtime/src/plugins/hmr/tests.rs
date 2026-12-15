//! Cases of packages/boot/hmr/tests (coordination, profile, watch-config,
//! module-files, package-reload's cache-less cases) against the port.
use super::glob::Ignored;
use super::module_files::ModuleFiles;
use super::urls::path_to_file_url;
use super::watch_config::{AwaitWriteFinish, ExactWatch, FileEvent, Refresh, WatchOptions};
use super::*;
use std::sync::atomic::AtomicUsize;

fn scratch() -> PathBuf {
    let dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"))
        .join("hmr-tests");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn tempdir(prefix: &str) -> tempfile::TempDir {
    tempfile::Builder::new().prefix(prefix).tempdir_in(scratch()).unwrap()
}

type Lines = Arc<Mutex<Vec<String>>>;
type Changed = Arc<Mutex<indexmap::IndexSet<PathBuf>>>;

struct Harness {
    hmr: Hmr,
    warns: Lines,
    changes: Lines,
}

fn harness(base_dir: &Path, config: Value, profile: Option<ProfileFacts>, recomposer: Option<Arc<dyn Recomposer>>) -> Harness {
    let warns: Lines = Arc::default();
    let changes: Lines = Arc::default();
    let hmr = Hmr::new(HmrParts {
        base_dir: base_dir.to_path_buf(),
        config: HmrConfig::parse(config).unwrap(),
        log: Log {
            warn: {
                let warns = warns.clone();
                Arc::new(move |line| warns.lock().unwrap().push(line))
            },
            info: Arc::new(|_| {}),
        },
        profile,
        recomposer,
        emit_change: {
            let changes = changes.clone();
            Arc::new(move |url: &str| changes.lock().unwrap().push(url.to_owned()))
        },
    });
    Harness { hmr, warns, changes }
}

async fn drain(hmr: &Hmr) -> Result<(), String> {
    hmr.run_exclusive(|| async { Ok::<(), String>(()) }).await
}

async fn reconcile(hmr: &Hmr, ids: Vec<String>) -> Result<ProfileReconciliation, String> {
    let inner = hmr.clone();
    hmr.run_exclusive(move || async move { inner.reconcile_profile(ids).await }).await
}

fn refresh_fn(f: impl Fn() -> BoxFuture<'static, Result<(), String>> + Send + Sync + 'static) -> Refresh {
    Arc::new(f)
}

fn noop() -> Refresh {
    refresh_fn(|| Box::pin(async { Ok(()) }))
}

fn changed(paths: &[PathBuf]) -> Changed {
    Arc::new(Mutex::new(paths.iter().cloned().collect()))
}

/// Let spawned tasks run.
async fn settle() {
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
}

// ---- coordination.spec.ts ----

#[tokio::test]
async fn serializes_mutations_rejects_nesting_and_keeps_the_queue_usable_after_failure() {
    let dir = tempdir("hmr-coord-");
    let h = harness(dir.path(), json!({ "root": [], "ignored": [], "debounce": 0 }), None, None);
    let order: Lines = Arc::default();
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let (entered_tx, entered_rx) = tokio::sync::oneshot::channel::<()>();
    let first = {
        let order = order.clone();
        tokio::spawn(h.hmr.run_exclusive(move || async move {
            order.lock().unwrap().push("1".into());
            entered_tx.send(()).unwrap();
            release_rx.await.unwrap();
            Err::<(), String>("partial package failure".into())
        }))
    };
    entered_rx.await.unwrap();
    let hmr = h.hmr.clone();
    let second = {
        let order = order.clone();
        tokio::spawn(h.hmr.run_exclusive(move || async move {
            order.lock().unwrap().push("2".into());
            let nested = hmr.run_exclusive(|| async { Ok::<(), String>(()) }).await;
            assert_eq!(nested.unwrap_err(), "HMR transactions cannot be nested");
            Ok::<(), String>(())
        }))
    };
    settle().await;
    assert_eq!(*order.lock().unwrap(), ["1"]);
    release_tx.send(()).unwrap();
    assert_eq!(first.await.unwrap().unwrap_err(), "partial package failure");
    second.await.unwrap().unwrap();
    assert_eq!(*order.lock().unwrap(), ["1", "2"]);
}

#[tokio::test]
async fn holds_configuration_handlers_behind_configuration_mutations() {
    let dir = tempdir("hmr-coord-");
    let filename = dir.path().join("package.json");
    std::fs::write(&filename, "{}").unwrap();
    let h = harness(dir.path(), json!({ "root": [], "awaitWriteFinish": false, "interval": 3_600_000 }), None, None);
    let order: Lines = Arc::default();
    let (refreshed_tx, mut refreshed_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
    let watch = {
        let order = order.clone();
        h.hmr
            .watch_config(
                &filename,
                refresh_fn(move || {
                    let order = order.clone();
                    let refreshed = refreshed_tx.clone();
                    Box::pin(async move {
                        order.lock().unwrap().push("refresh".into());
                        let _ = refreshed.send(());
                        Ok(())
                    })
                }),
            )
            .await
            .unwrap()
    };
    // The initial scan added the existing file: let that refresh finish.
    refreshed_rx.recv().await.unwrap();
    order.lock().unwrap().clear();
    let again = h.hmr.watch_config(&filename, noop()).await;
    assert!(again.err().unwrap().contains("already registered"));
    let (release_tx, release_rx) = tokio::sync::oneshot::channel::<()>();
    let (entered_tx, entered_rx) = tokio::sync::oneshot::channel::<()>();
    let change = {
        let order = order.clone();
        tokio::spawn(h.hmr.run_exclusive(move || async move {
            entered_tx.send(()).unwrap();
            release_rx.await.unwrap();
            order.lock().unwrap().push("write".into());
            Ok::<(), String>(())
        }))
    };
    entered_rx.await.unwrap();
    watch.watch.lock().unwrap().as_ref().unwrap().emit(FileEvent::Change);
    settle().await;
    assert!(order.lock().unwrap().is_empty());
    release_tx.send(()).unwrap();
    change.await.unwrap().unwrap();
    refreshed_rx.recv().await.unwrap();
    watch.dispose().await;
    assert_eq!(*order.lock().unwrap(), ["write", "refresh"]);
}

#[tokio::test]
async fn reports_unrelated_lock_file_notifications_without_reloading() {
    let dir = tempdir("hmr-coord-");
    let real = dunce::canonicalize(dir.path()).unwrap();
    let h = harness(&real, json!({ "root": [], "ignored": [], "debounce": 0 }), None, None);
    h.hmr.dispatch_modules(changed(&[real.join("package.json.lock")]), real.clone()).await;
    assert_eq!(*h.changes.lock().unwrap(), [path_to_file_url(&real.join("package.json.lock"))]);
    assert!(h.warns.lock().unwrap().is_empty());
}

#[tokio::test]
async fn can_dispose_hmr_from_its_own_transaction_without_waiting_on_itself() {
    let dir = tempdir("hmr-coord-");
    let h = harness(dir.path(), json!({ "root": [] }), None, None);
    let hmr = h.hmr.clone();
    h.hmr
        .run_exclusive(move || async move {
            hmr.close().await;
            Ok::<(), String>(())
        })
        .await
        .unwrap();
    assert_eq!(drain(&h.hmr).await.unwrap_err(), "HMR is disposed");
}

#[tokio::test]
async fn skips_registered_exact_paths_and_announces_other_module_changes() {
    let dir = tempdir("hmr-coord-");
    let real = dunce::canonicalize(dir.path()).unwrap();
    let file = real.join("nested.yml");
    std::fs::write(&file, "[]\n").unwrap();
    let h = harness(&real, json!({ "root": [], "awaitWriteFinish": false, "interval": 3_600_000 }), None, None);
    let watch = h.hmr.watch_config(&file, noop()).await.unwrap();
    h.hmr.dispatch_modules(changed(&[file.clone(), real.join("ack.txt")]), real.clone()).await;
    assert_eq!(*h.changes.lock().unwrap(), [path_to_file_url(&real.join("ack.txt"))]);
    watch.dispose().await;
    // Once released, the same file is announced.
    h.hmr.dispatch_modules(changed(&[file.clone()]), real.clone()).await;
    assert_eq!(h.changes.lock().unwrap().last().unwrap(), &path_to_file_url(&file));
}

#[tokio::test]
async fn leaves_profile_manifests_outside_node_modules_unannounced() {
    let dir = tempdir("hmr-coord-");
    let real = dunce::canonicalize(dir.path()).unwrap();
    let h = harness(&real, json!({ "root": [] }), None, None);
    let dep = real.join("node_modules/dep/package.json");
    h.hmr.dispatch_modules(changed(&[real.join("pkg/package.json"), dep.clone()]), real.clone()).await;
    assert_eq!(*h.changes.lock().unwrap(), [path_to_file_url(&dep)]);
}

#[tokio::test]
async fn closes_an_exact_watcher_from_its_running_transaction() {
    let dir = tempdir("hmr-coord-");
    let h = harness(dir.path(), json!({ "root": [] }), None, None);
    let watch = Arc::new(h.hmr.watch_config(&dir.path().join("missing.yml"), noop()).await.unwrap());
    let inner = watch.clone();
    h.hmr
        .run_exclusive(move || async move {
            inner.dispose().await;
            Ok::<(), String>(())
        })
        .await
        .unwrap();
}

// ---- profile.spec.ts (recomposition supplied by a recording Recomposer) ----

#[derive(Default)]
struct Recording {
    /// The profile, home and overlay patch texts each recomposition read.
    recomposed: Mutex<Vec<Vec<Option<String>>>>,
    loaded: Mutex<Option<Vec<String>>>,
    warnings: Vec<String>,
    fail: Mutex<Option<String>>,
    /// Modules the next recomposition loads.
    loads: Mutex<Vec<String>>,
}

impl Recomposer for Recording {
    fn prepare(&self, profile: &ProfileFacts) -> Result<Prepared, String> {
        let read = |path: &Path| std::fs::read_to_string(path).ok();
        let mut texts = vec![read(&profile.patch_path), read(&profile.home.join("cordis.patch.yml"))];
        for overlay in &profile.overlay_paths {
            match std::fs::read_to_string(overlay) {
                Ok(text) => texts.push(Some(text)),
                Err(error) => return Err(format!("dsh: failed to read overlay {}: {error}", overlay.display())),
            }
        }
        Ok(Prepared(Box::new(texts)))
    }
    fn loaded_modules(&self) -> Option<Vec<String>> {
        self.loaded.lock().unwrap().clone()
    }
    fn recompose(&self, prepared: Prepared, _required: Vec<String>) -> BoxFuture<'static, Result<Recomposition, String>> {
        let texts = *prepared.0.downcast::<Vec<Option<String>>>().unwrap();
        self.recomposed.lock().unwrap().push(texts);
        let loads = std::mem::take(&mut *self.loads.lock().unwrap());
        if let Some(loaded) = self.loaded.lock().unwrap().as_mut() {
            loaded.extend(loads);
        }
        let result = match self.fail.lock().unwrap().clone() {
            Some(error) => Err(error),
            None => Ok(Recomposition { warnings: self.warnings.clone(), restart_reason: None }),
        };
        Box::pin(async move { result })
    }
}

struct ProfileFixture {
    _home: tempfile::TempDir,
    home: PathBuf,
    dir: PathBuf,
    profile: ProfileFacts,
    recording: Arc<Recording>,
    h: Harness,
    watches: Vec<ConfigWatch>,
}

impl ProfileFixture {
    fn count(&self) -> usize {
        self.recording.recomposed.lock().unwrap().len()
    }
    fn last(&self) -> Vec<Option<String>> {
        self.recording.recomposed.lock().unwrap().last().cloned().unwrap()
    }
    /// Deliver a change to watch `index` (profile, home, overlays..., manifest).
    fn emit(&self, index: usize) {
        self.watches[index].watch.lock().unwrap().as_ref().unwrap().emit(FileEvent::Change);
    }
    fn commit(&self) {
        self.h.hmr.on_application_ready();
    }
    /// Readiness, then the initial-scan refreshes; returns with clean logs.
    async fn started(&self) {
        self.commit();
        drain(&self.h.hmr).await.unwrap();
        settle().await;
        drain(&self.h.hmr).await.unwrap();
        self.h.warns.lock().unwrap().clear();
    }
}

async fn profile_fixture(overlays: &[&str], recording: Recording, edit: impl FnOnce(&ProfileFacts)) -> ProfileFixture {
    let home_dir = tempdir("hmr-profile-");
    let home = dunce::canonicalize(home_dir.path()).unwrap();
    let dir = home.join("profiles/test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("package.json"), r#"{"name":"test","dsh":{"profile":{"bundles":[]}}}"#).unwrap();
    std::fs::write(dir.join("cordis.patch.yml"), "- id: probe\n  config: { value: initial }\n").unwrap();
    let overlay_paths = overlays
        .iter()
        .enumerate()
        .map(|(index, text)| {
            let path = home.join(format!("overlay-{index}.yml"));
            std::fs::write(&path, text).unwrap();
            path
        })
        .collect();
    let profile = ProfileFacts {
        dir: dir.clone(),
        patch_path: dir.join("cordis.patch.yml"),
        home: home.clone(),
        overlay_paths,
        started_bundles: json!([]),
    };
    edit(&profile);
    let recording = Arc::new(recording);
    // Watches are driven by emit(), as the original specs drive mocked watchers.
    let h = harness(
        &dir,
        json!({ "root": [], "awaitWriteFinish": false, "interval": 3_600_000 }),
        Some(profile.clone()),
        Some(recording.clone()),
    );
    let watches = h.hmr.watch_profile().unwrap();
    ProfileFixture { _home: home_dir, home, dir, profile, recording, h, watches }
}

#[tokio::test]
async fn waits_for_application_readiness_and_applies_profile_home_and_manifest_changes() {
    let f = profile_fixture(&[], Recording::default(), |_| {}).await;
    std::fs::write(&f.profile.patch_path, "- id: probe\n  config: { value: edited }\n").unwrap();
    f.emit(0);
    let drained = tokio::spawn({
        let hmr = f.h.hmr.clone();
        async move { drain(&hmr).await }
    });
    settle().await;
    assert!(!drained.is_finished());
    assert_eq!(f.count(), 0);
    f.commit();
    drained.await.unwrap().unwrap();
    assert_eq!(f.count(), 1);
    assert_eq!(f.last()[0].as_deref(), Some("- id: probe\n  config: { value: edited }\n"));
    let home_patch = f.home.join("cordis.patch.yml");
    std::fs::write(&home_patch, "- id: probe\n  config: { value: home }\n").unwrap();
    f.emit(1);
    drain(&f.h.hmr).await.unwrap();
    assert_eq!(f.count(), 2);
    assert_eq!(f.last()[1].as_deref(), Some("- id: probe\n  config: { value: home }\n"));
    std::fs::remove_file(&home_patch).unwrap();
    f.emit(1);
    drain(&f.h.hmr).await.unwrap();
    assert_eq!(f.count(), 3);
    assert_eq!(f.last()[1], None);
    // The manifest's bundle list is unchanged: nothing recomposes.
    f.emit(2);
    drain(&f.h.hmr).await.unwrap();
    settle().await;
    drain(&f.h.hmr).await.unwrap();
    assert_eq!(f.count(), 3);
    assert!(f.h.warns.lock().unwrap().iter().all(|line| line == "restart required: module-comparison"));
}

#[tokio::test]
async fn ignores_dependency_only_manifest_changes_and_reloads_a_changed_bundle_list() {
    let f = profile_fixture(&[], Recording::default(), |_| {}).await;
    f.started().await;
    let base = f.count();
    let manifest = f.dir.join("package.json");
    // A patch edit whose own notification has not arrived yet is not applied
    // by a manifest notification that leaves the bundle list unchanged.
    std::fs::write(&f.profile.patch_path, "- id: probe\n  config: { value: pending }\n").unwrap();
    std::fs::write(&manifest, r#"{"name":"test","dependencies":{"added":"1.0.0"},"dsh":{"profile":{}}}"#).unwrap();
    f.emit(2);
    drain(&f.h.hmr).await.unwrap();
    assert_eq!(f.count(), base);
    std::fs::write(&manifest, r#"{"name":"test","dependencies":{"added":"1.0.0"},"dsh":{"profile":{"bundles":["added"]}}}"#)
        .unwrap();
    f.emit(2);
    drain(&f.h.hmr).await.unwrap();
    assert_eq!(f.count(), base + 1);
    assert_eq!(f.last()[0].as_deref(), Some("- id: probe\n  config: { value: pending }\n"));
    // Unchanged inputs: the patch notification recomposes nothing.
    f.emit(0);
    drain(&f.h.hmr).await.unwrap();
    assert_eq!(f.count(), base + 1);
}

#[tokio::test]
async fn cancels_queued_reloads_when_the_application_exits_before_readiness() {
    let f = profile_fixture(&[], Recording::default(), |_| {}).await;
    f.emit(0);
    f.h.hmr.decide_ready(false);
    f.h.hmr.close().await;
    f.commit();
    settle().await;
    assert_eq!(f.count(), 0);
    assert_eq!(drain(&f.h.hmr).await.unwrap_err(), "HMR is disposed");
}

#[tokio::test]
async fn reports_unreadable_inputs_and_recovers_after_the_file_is_corrected() {
    let f = profile_fixture(&[], Recording::default(), |_| {}).await;
    f.started().await;
    let base = f.count();
    let original = std::fs::read_to_string(&f.profile.patch_path).unwrap();
    std::fs::remove_file(&f.profile.patch_path).unwrap();
    std::fs::create_dir(&f.profile.patch_path).unwrap();
    f.emit(0);
    drain(&f.h.hmr).await.unwrap();
    settle().await;
    {
        let warns = f.h.warns.lock().unwrap();
        assert_eq!(warns[0], format!("config reload at {} failed", f.profile.patch_path.display()));
        assert!(warns[1].starts_with("EISDIR: illegal operation on a directory, open"), "{warns:?}");
    }
    std::fs::remove_dir(&f.profile.patch_path).unwrap();
    std::fs::write(&f.profile.patch_path, &original).unwrap();
    f.emit(0);
    drain(&f.h.hmr).await.unwrap();
    // The inputs equal the last applied ones: nothing to recompose.
    assert_eq!(f.count(), base);
}

#[tokio::test]
async fn logs_unchanged_inactive_entries_while_applying_an_unrelated_file_edit() {
    let recording = Recording { warnings: vec!["missing (./missing.mjs): not found".into()], ..Recording::default() };
    let f = profile_fixture(&[], recording, |_| {}).await;
    f.started().await;
    std::fs::write(&f.profile.patch_path, "- id: probe\n  config: { value: edited }\n").unwrap();
    f.emit(0);
    drain(&f.h.hmr).await.unwrap();
    let warns = f.h.warns.lock().unwrap().clone();
    assert_eq!(warns, ["restart required: module-comparison", "missing (./missing.mjs): not found"]);
}

#[tokio::test]
async fn applies_a_patch_edited_after_boot_parsing_but_before_watcher_registration() {
    let f = profile_fixture(&[], Recording::default(), |profile| {
        std::fs::write(&profile.patch_path, "- id: probe\n  config: { value: edited-during-boot }\n").unwrap();
    })
    .await;
    f.commit();
    f.emit(0);
    drain(&f.h.hmr).await.unwrap();
    assert_eq!(f.last()[0].as_deref(), Some("- id: probe\n  config: { value: edited-during-boot }\n"));
}

#[tokio::test]
async fn keeps_the_running_configuration_when_an_overlay_file_disappears_and_recovers_when_it_returns() {
    let f = profile_fixture(&["- id: probe\n  config: { value: overlay }\n"], Recording::default(), |_| {}).await;
    f.started().await;
    let base = f.count();
    let overlay = f.profile.overlay_paths[0].clone();
    std::fs::remove_file(&overlay).unwrap();
    f.emit(2);
    drain(&f.h.hmr).await.unwrap();
    settle().await;
    assert_eq!(f.count(), base);
    let expected = format!("dsh: failed to read overlay {}", overlay.display());
    assert!(f.h.warns.lock().unwrap().iter().any(|line| line.starts_with(&expected)));
    std::fs::write(&overlay, "- id: probe\n  config: { value: restored }\n").unwrap();
    f.emit(2);
    drain(&f.h.hmr).await.unwrap();
    assert_eq!(f.count(), base + 1);
    assert_eq!(f.last()[2].as_deref(), Some("- id: probe\n  config: { value: restored }\n"));
}

#[cfg(unix)]
#[tokio::test]
async fn watches_a_home_patch_also_named_by_repeated_or_linked_directory_overlays_once() {
    let home_dir = tempdir("hmr-profile-");
    let home = dunce::canonicalize(home_dir.path()).unwrap();
    std::fs::write(home.join("cordis.patch.yml"), "[]\n").unwrap();
    std::os::unix::fs::symlink(&home, home.join("alias-2")).unwrap();
    let dir = home.join("profiles/test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("package.json"), "{}").unwrap();
    let profile = ProfileFacts {
        dir: dir.clone(),
        patch_path: dir.join("cordis.patch.yml"),
        home: home.clone(),
        overlay_paths: vec![home.join("cordis.patch.yml"), home.join("cordis.patch.yml"), home.join("alias-2/cordis.patch.yml")],
        started_bundles: json!([]),
    };
    let h = harness(&dir, json!({ "root": [], "interval": 3_600_000 }), Some(profile), Some(Arc::new(Recording::default())));
    let watches = h.hmr.watch_profile().unwrap();
    // The profile patch, the home patch once, and the manifest.
    assert_eq!(watches.len(), 3);
}

#[tokio::test]
async fn rejects_reconciliation_outside_a_transaction_and_without_a_profile() {
    let dir = tempdir("hmr-profile-");
    let h = harness(dir.path(), json!({ "root": [] }), None, None);
    assert_eq!(h.hmr.reconcile_profile(vec![]).await.unwrap_err(), "HMR profile reconciliation must run inside runExclusive");
    assert_eq!(reconcile(&h.hmr, vec![]).await.unwrap_err(), "HMR profile reconciliation requires profileContext");
}

// ---- package-reload.spec.ts: the cases without Node module caches ----

#[tokio::test]
async fn requests_a_restart_for_module_replacement_without_inspectable_caches() {
    let f = profile_fixture(&[], Recording::default(), |_| {}).await;
    f.started().await;
    let result = reconcile(&f.h.hmr, vec![]).await.unwrap();
    assert_eq!(
        result,
        ProfileReconciliation { warnings: vec![], pending: vec![], restart_reason: Some("module-comparison".into()) }
    );
    assert!(f.h.warns.lock().unwrap().is_empty());
}

#[tokio::test]
async fn reports_no_restart_when_the_loaded_modules_are_unchanged() {
    let recording = Recording { loaded: Mutex::new(Some(vec![])), ..Recording::default() };
    let f = profile_fixture(&[], recording, |_| {}).await;
    f.started().await;
    assert_eq!(reconcile(&f.h.hmr, vec![]).await.unwrap(), ProfileReconciliation::default());
}

#[tokio::test]
async fn reports_a_required_restart_when_the_profile_packages_cannot_be_listed() {
    let recording = Recording { loaded: Mutex::new(Some(vec![])), ..Recording::default() };
    let f = profile_fixture(&[], recording, |_| {}).await;
    f.started().await;
    let base = f.count();
    std::fs::create_dir_all(f.dir.join("node_modules")).unwrap();
    std::fs::write(f.dir.join("node_modules/@broken"), "").unwrap();
    let result = reconcile(&f.h.hmr, vec![]).await.unwrap();
    assert_eq!(result.restart_reason.as_deref(), Some("module-comparison"));
    assert_eq!(f.count(), base + 1);
    let warns = f.h.warns.lock().unwrap().clone();
    assert_eq!(warns[0], "comparing loaded modules with disk failed; module replacement was not completed");
    assert!(warns[1].starts_with("ENOTDIR: not a directory, scandir"), "{warns:?}");
}

#[tokio::test]
async fn keeps_a_changed_module_pending_and_reports_it_from_its_watch() {
    let f = profile_fixture(&[], Recording::default(), |_| {}).await;
    let module = f.dir.join("node_modules/addon/index.mjs");
    std::fs::create_dir_all(module.parent().unwrap()).unwrap();
    std::fs::write(&module, "export default 1\n").unwrap();
    let url = path_to_file_url(&dunce::canonicalize(&module).unwrap());
    *f.recording.loaded.lock().unwrap() = Some(vec![url.clone()]);
    // Recorded at readiness, written afterwards: changed.
    f.commit();
    std::fs::write(&module, "export default 22\n").unwrap();
    f.h.warns.lock().unwrap().clear();
    drain(&f.h.hmr).await.unwrap();
    let warns = f.h.warns.lock().unwrap().clone();
    assert_eq!(
        warns,
        [format!(
            "changed modules keep running their previous code until a restart: [ {{ url: '{url}', reason: 'module-comparison' }}, [length]: 1 ]"
        )]
    );
    // Still pending at the next reconciliation: retained, never replaced.
    let result = reconcile(&f.h.hmr, vec![]).await.unwrap();
    assert_eq!(result.pending, [PendingModule { url, reason: "module-comparison".into() }]);
    assert_eq!(result.restart_reason, None);
}

#[tokio::test]
async fn propagates_a_recomposition_failure_and_keeps_the_queue_usable() {
    let f = profile_fixture(&[], Recording::default(), |_| {}).await;
    f.started().await;
    *f.recording.fail.lock().unwrap() = Some("publication failed".into());
    assert_eq!(reconcile(&f.h.hmr, vec!["a".into()]).await.unwrap_err(), "publication failed");
    drain(&f.h.hmr).await.unwrap();
}

// ---- watch-config.spec.ts ----

fn counter_refresh(calls: Arc<AtomicUsize>) -> Refresh {
    refresh_fn(move || {
        calls.fetch_add(1, Ordering::SeqCst);
        Box::pin(async { Ok(()) })
    })
}

fn reading_refresh(filename: PathBuf, observed: Lines) -> Refresh {
    refresh_fn(move || {
        let text = std::fs::read_to_string(&filename).unwrap_or_else(|_| "missing".into());
        observed.lock().unwrap().push(text);
        Box::pin(async { Ok(()) })
    })
}

fn warn_sink() -> (watch_config::Warn, Lines) {
    let lines: Lines = Arc::default();
    let sink = lines.clone();
    (Arc::new(move |line| sink.lock().unwrap().push(line)), lines)
}

fn seen(observed: &Lines, text: &str) -> bool {
    observed.lock().unwrap().iter().any(|line| line == text)
}

async fn eventually(check: impl Fn() -> bool, what: &str) {
    for _ in 0..2000 {
        if check() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("{what}");
}

#[cfg(unix)]
#[tokio::test(start_paused = true)]
async fn excludes_siblings_while_observing_config_replacement_through_an_alias() {
    for missing_parents in [false, true] {
        let root = tempdir("hmr-config-scope-");
        let target = root.path().join("target");
        std::fs::create_dir(&target).unwrap();
        let alias = root.path().join("alias");
        std::os::unix::fs::symlink(&target, &alias).unwrap();
        let filename = if missing_parents { alias.join("later/nested/package.json") } else { alias.join("package.json") };
        std::fs::write(alias.join("package.json.lock"), "held").unwrap();
        if !missing_parents {
            std::fs::write(&filename, "initial").unwrap();
        }
        let observed: Lines = Arc::default();
        let (warn, _) = warn_sink();
        let refresh = reading_refresh(filename.clone(), observed.clone());
        let watch = ExactWatch::start(&filename, WatchOptions::default(), refresh, warn, Arc::default()).unwrap();
        let expected = dunce::canonicalize(&target).unwrap().join(filename.strip_prefix(&alias).unwrap());
        assert_eq!(watch.target(), expected);
        std::fs::create_dir_all(filename.parent().unwrap()).unwrap();
        std::fs::write(alias.join("package.json.lock"), "held again").unwrap();
        let tmp = filename.with_extension("tmp");
        std::fs::write(&tmp, "created").unwrap();
        std::fs::rename(&tmp, &filename).unwrap();
        eventually(|| seen(&observed, "created"), "created config was not observed").await;
        std::fs::write(&tmp, "replaced").unwrap();
        std::fs::rename(&tmp, &filename).unwrap();
        eventually(|| seen(&observed, "replaced"), "replaced config was not observed").await;
        assert!(!observed.lock().unwrap().iter().any(|text| text.starts_with("held")));
        watch.close(false).await;
    }
}

#[cfg(unix)]
#[tokio::test(start_paused = true)]
async fn collapses_filesystem_aliases_before_registering_an_exact_watch() {
    let target = tempdir("hmr-canonical-");
    let alias = target.path().with_extension("alias");
    std::os::unix::fs::symlink(target.path(), &alias).unwrap();
    let h = harness(target.path(), json!({ "root": [] }), None, None);
    let _first = h.hmr.watch_config(&alias.join("plugins.yml"), noop()).await.unwrap();
    let real = dunce::canonicalize(target.path()).unwrap().join("plugins.yml");
    let second = h.hmr.watch_config(&real, noop()).await;
    std::fs::remove_file(&alias).unwrap();
    assert!(second.err().unwrap().contains("config path already registered"));
}

#[tokio::test(start_paused = true)]
async fn observes_add_change_and_unlink_outside_its_module_roots() {
    let dir = tempdir("hmr-config-");
    let filename = dir.path().join("plugins.yml");
    let h = harness(dir.path(), json!({ "root": [] }), None, None);
    let observed: Lines = Arc::default();
    let _watch = h.hmr.watch_config(&filename, reading_refresh(filename.clone(), observed.clone())).await.unwrap();
    std::fs::write(&filename, "one").unwrap();
    eventually(|| seen(&observed, "one"), "HMR did not observe config creation").await;
    // The poll compares stats; the check disk stamps whole seconds, so a
    // same-size rewrite within one second would look unchanged.
    std::fs::write(&filename, "two!").unwrap();
    eventually(|| seen(&observed, "two!"), "HMR did not observe config change").await;
    std::fs::remove_file(&filename).unwrap();
    eventually(|| seen(&observed, "missing"), "HMR did not observe config removal").await;
}

#[tokio::test(start_paused = true)]
async fn observes_creation_when_the_config_parent_did_not_exist_at_registration() {
    let root = tempdir("hmr-config-");
    let dir = root.path().join("later");
    let filename = dir.join("plugins.yml");
    let observed: Lines = Arc::default();
    let (warn, _) = warn_sink();
    let refresh = reading_refresh(filename.clone(), observed.clone());
    let watch = ExactWatch::start(&filename, WatchOptions::default(), refresh, warn, Arc::default()).unwrap();
    std::fs::create_dir(&dir).unwrap();
    std::fs::write(&filename, "created").unwrap();
    eventually(|| seen(&observed, "created"), "HMR did not observe config creation under a new parent").await;
    watch.close(false).await;
}

#[tokio::test(start_paused = true)]
async fn processes_events_for_a_watcher_registered_during_a_transaction() {
    let dir = tempdir("hmr-transaction-watch-");
    let filename = dir.path().join("plugins.yml");
    let h = harness(dir.path(), json!({ "root": [] }), None, None);
    let observed: Lines = Arc::default();
    let hmr = h.hmr.clone();
    let refresh = reading_refresh(filename.clone(), observed.clone());
    let path = filename.clone();
    let _watch = h.hmr.run_exclusive(move || async move { hmr.watch_config(&path, refresh).await }).await.unwrap();
    std::fs::write(&filename, "created-after-transaction").unwrap();
    eventually(|| seen(&observed, "created-after-transaction"), "event after the transaction").await;
    assert!(h.warns.lock().unwrap().is_empty());
}

#[tokio::test]
async fn serializes_refreshes_and_waits_for_them_during_disposal() {
    let dir = tempdir("hmr-config-");
    let filename = dir.path().join("plugins.yml");
    let calls = Arc::new(AtomicUsize::new(0));
    let active = Arc::new(AtomicUsize::new(0));
    let max_active = Arc::new(AtomicUsize::new(0));
    let (release_tx, release_rx) = tokio::sync::watch::channel(false);
    let (started_tx, mut started_rx) = tokio::sync::mpsc::unbounded_channel::<()>();
    let refresh = {
        let (calls, active, max_active) = (calls.clone(), active.clone(), max_active.clone());
        refresh_fn(move || {
            let (calls, active, max_active) = (calls.clone(), active.clone(), max_active.clone());
            let mut release = release_rx.clone();
            let started = started_tx.clone();
            Box::pin(async move {
                let now = active.fetch_add(1, Ordering::SeqCst) + 1;
                max_active.fetch_max(now, Ordering::SeqCst);
                if calls.fetch_add(1, Ordering::SeqCst) == 0 {
                    let _ = started.send(());
                    let _ = release.wait_for(|released| *released).await;
                }
                active.fetch_sub(1, Ordering::SeqCst);
                Ok(())
            })
        })
    };
    let (warn, _) = warn_sink();
    let options = WatchOptions { await_write_finish: None, interval: Duration::from_secs(3600) };
    let watch = Arc::new(ExactWatch::start(&filename, options, refresh, warn, Arc::default()).unwrap());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    watch.emit(FileEvent::Add);
    started_rx.recv().await.unwrap();
    watch.emit(FileEvent::Change);
    watch.emit(FileEvent::Unlink);
    let disposal = tokio::spawn({
        let watch = watch.clone();
        async move { watch.close(false).await }
    });
    settle().await;
    assert!(!disposal.is_finished());
    release_tx.send(true).unwrap();
    disposal.await.unwrap();
    assert_eq!(max_active.load(Ordering::SeqCst), 1);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test(start_paused = true)]
async fn observes_consecutive_writes_after_the_previous_configuration_was_applied() {
    let dir = tempdir("hmr-consecutive-");
    let filename = dir.path().join("package.json");
    std::fs::write(&filename, "init").unwrap();
    let observed: Lines = Arc::default();
    let refresh = {
        let (filename, observed) = (filename.clone(), observed.clone());
        refresh_fn(move || {
            let value = std::fs::read_to_string(&filename).unwrap();
            observed.lock().unwrap().push(value.clone());
            if value == "enabled" {
                std::fs::write(&filename, "disabled").unwrap();
            }
            Box::pin(async { Ok(()) })
        })
    };
    let (warn, _) = warn_sink();
    let watch = ExactWatch::start(&filename, WatchOptions::default(), refresh, warn, Arc::default()).unwrap();
    settle().await;
    observed.lock().unwrap().clear();
    std::fs::write(&filename, "enabled").unwrap();
    eventually(|| observed.lock().unwrap().len() >= 2, "both writes").await;
    assert_eq!(*observed.lock().unwrap(), ["enabled", "disabled"]);
    watch.close(false).await;
}

#[test]
fn rejects_a_patch_path_whose_parent_is_a_regular_file() {
    let dir = tempdir("hmr-patch-parent-");
    let parent = dir.path().join("file");
    std::fs::write(&parent, "").unwrap();
    let error = watch_config::find_watch_root(&parent.join("plugins.yml")).unwrap_err();
    assert!(error.contains("config watch parent is not a directory"), "{error}");
}

#[test]
fn finds_the_nearest_existing_parent_and_its_depth() {
    let dir = tempdir("hmr-patch-root-");
    let real = dunce::canonicalize(dir.path()).unwrap();
    let found = watch_config::find_watch_root(&dir.path().join("a/b/c.yml")).unwrap();
    assert_eq!(found, watch_config::WatchTarget { filename: real.join("a/b/c.yml"), root: real, depth: 2 });
}

#[tokio::test]
async fn logs_refresh_failure_and_continues_processing_later_events() {
    let dir = tempdir("hmr-patch-failure-");
    let filename = dir.path().join("plugins.yml");
    let calls = Arc::new(AtomicUsize::new(0));
    let refresh = {
        let calls = calls.clone();
        refresh_fn(move || {
            let first = calls.fetch_add(1, Ordering::SeqCst) == 0;
            Box::pin(async move {
                if first {
                    Err("42".into())
                } else {
                    Ok(())
                }
            })
        })
    };
    let (warn, warns) = warn_sink();
    let options = WatchOptions { await_write_finish: None, interval: Duration::from_secs(3600) };
    let watch = ExactWatch::start(&filename, options, refresh, warn, Arc::default()).unwrap();
    watch.emit(FileEvent::Change);
    eventually(|| warns.lock().unwrap().len() == 2, "two warnings").await;
    assert_eq!(*warns.lock().unwrap(), [format!("config reload at {} failed", filename.display()), "42".to_owned()]);
    watch.emit(FileEvent::Change);
    eventually(|| calls.load(Ordering::SeqCst) == 2, "second refresh").await;
    watch.close(false).await;
}

#[tokio::test(start_paused = true)]
async fn await_write_finish_absorbs_events_until_the_size_holds_for_the_threshold() {
    let dir = tempdir("hmr-awf-");
    let filename = dir.path().join("plugins.yml");
    std::fs::write(&filename, "a").unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let (warn, _) = warn_sink();
    let options = WatchOptions { await_write_finish: Some(AwaitWriteFinish::default()), interval: Duration::from_secs(3600) };
    let watch = ExactWatch::start(&filename, options, counter_refresh(calls.clone()), warn, Arc::default()).unwrap();
    // The initial add is not stabilized.
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    let start = tokio::time::Instant::now();
    watch.emit(FileEvent::Change);
    tokio::time::sleep(Duration::from_millis(1500)).await;
    // A second event while pending only moves the last change.
    watch.emit(FileEvent::Change);
    tokio::time::sleep(Duration::from_millis(1900)).await;
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    eventually(|| calls.load(Ordering::SeqCst) == 2, "stabilized change").await;
    assert!(start.elapsed() >= Duration::from_millis(3500));
    // A removal cancels a pending change and reports the unlink at once
    // (chokidar `_remove`); a later creation starts a new wait.
    watch.emit(FileEvent::Change);
    std::fs::remove_file(&filename).unwrap();
    watch.emit(FileEvent::Unlink);
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    std::fs::write(&filename, "back").unwrap();
    watch.emit(FileEvent::Add);
    tokio::time::sleep(Duration::from_millis(1000)).await;
    assert_eq!(calls.load(Ordering::SeqCst), 3);
    eventually(|| calls.load(Ordering::SeqCst) == 4, "restored file").await;
    // A removal of a file whose addition is still pending emits nothing.
    std::fs::remove_file(&filename).unwrap();
    std::fs::write(&filename, "again").unwrap();
    watch.emit(FileEvent::Add);
    std::fs::remove_file(&filename).unwrap();
    watch.emit(FileEvent::Unlink);
    tokio::time::sleep(Duration::from_secs(5)).await;
    assert_eq!(calls.load(Ordering::SeqCst), 4);
    watch.close(false).await;
}

#[tokio::test(start_paused = true)]
async fn observes_a_config_deleted_while_its_write_settles_and_restored_later() {
    let dir = tempdir("hmr-awf-restore-");
    let filename = dir.path().join("plugins.yml");
    std::fs::write(&filename, "first").unwrap();
    let observed: Lines = Arc::default();
    let (warn, _) = warn_sink();
    let refresh = reading_refresh(filename.clone(), observed.clone());
    let watch = ExactWatch::start(&filename, WatchOptions::default(), refresh, warn, Arc::default()).unwrap();
    // The write starts a stability wait; the file is gone before it settles.
    std::fs::write(&filename, "second!").unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;
    std::fs::remove_file(&filename).unwrap();
    eventually(|| seen(&observed, "missing"), "removal during a pending write").await;
    std::fs::write(&filename, "restored-content").unwrap();
    eventually(|| seen(&observed, "restored-content"), "restored config").await;
    watch.close(false).await;
}

#[tokio::test(start_paused = true)]
async fn observes_an_atomic_replace_while_a_write_settles() {
    let dir = tempdir("hmr-awf-atomic-");
    let filename = dir.path().join("plugins.yml");
    std::fs::write(&filename, "first").unwrap();
    let observed: Lines = Arc::default();
    let (warn, _) = warn_sink();
    let refresh = reading_refresh(filename.clone(), observed.clone());
    let watch = ExactWatch::start(&filename, WatchOptions::default(), refresh, warn, Arc::default()).unwrap();
    std::fs::write(&filename, "second!").unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;
    let tmp = dir.path().join("plugins.yml.tmp");
    std::fs::write(&tmp, "replaced-atomically").unwrap();
    std::fs::rename(&tmp, &filename).unwrap();
    eventually(|| seen(&observed, "replaced-atomically"), "atomic replace").await;
    assert!(!seen(&observed, "missing"));
    watch.close(false).await;
}

#[test]
fn parses_await_write_finish_options() {
    assert_eq!(WatchOptions::from_config(&json!({})), WatchOptions::default());
    assert_eq!(WatchOptions::from_config(&json!({ "awaitWriteFinish": false })).await_write_finish, None);
    let custom = WatchOptions::from_config(&json!({ "awaitWriteFinish": { "stabilityThreshold": 50 }, "interval": 20 }));
    let expected = WatchOptions {
        await_write_finish: Some(AwaitWriteFinish {
            stability_threshold: Duration::from_millis(50),
            poll_interval: Duration::from_millis(100),
        }),
        interval: Duration::from_millis(20),
    };
    assert_eq!(custom, expected);
}

// ---- module-files.spec.ts ----

#[test]
fn reads_the_time_from_a_new_marker_file_and_removes_it() {
    let temp = tempdir("hmr-clock-");
    let time = ModuleFiles::default().now_in(temp.path());
    assert!(time > 0.0);
    assert_eq!(std::fs::read_dir(temp.path()).unwrap().count(), 0);
}

#[test]
fn falls_back_to_the_system_clock_when_no_marker_can_be_created() {
    let temp = tempdir("hmr-clock-");
    let before = crate::plugins::now_ms() as f64;
    assert!(ModuleFiles::default().now_in(&temp.path().join("missing")) >= before);
}

#[test]
fn keeps_a_module_whose_file_gains_a_hard_link_and_flags_a_rewrite() {
    let temp = tempdir("hmr-files-");
    let file = dunce::canonicalize(temp.path()).unwrap().join("index.mjs");
    std::fs::write(&file, "1").unwrap();
    let url = path_to_file_url(&file);
    let mut files = ModuleFiles::default();
    files.observe([&url], None, None, None);
    std::fs::hard_link(&file, file.with_extension("link")).unwrap();
    assert!(files.compare([&url]).stale.is_empty());
    std::fs::write(&file, "22").unwrap();
    assert!(files.compare([&url]).stale.contains(&url));
    std::fs::remove_file(&file).unwrap();
    assert_eq!(files.compare([&url]).seen.get(&url), Some(&None));
}

// ---- configuration and helpers ----

#[test]
fn parses_the_cordis_compatible_configuration() {
    let config = HmrConfig::parse(json!({})).unwrap();
    assert_eq!(config.root, ["."]);
    assert_eq!(config.ignored, ["**/node_modules", "**/.*", "cache", "data"]);
    assert_eq!(config.debounce, 100);
    assert_eq!(config.base, None);
    assert!(HmrConfig::parse(json!({ "debounce": -1 })).is_err());
    assert!(HmrConfig::parse(json!({ "root": "." })).is_err());
}

#[test]
fn matches_ignored_patterns_like_picomatch() {
    let ignored = Ignored::new(&["**/node_modules".into(), "**/.*".into(), "cache".into(), "data".into()]);
    for path in ["node_modules", "a/node_modules", ".git", "a/.env", "cache", "data"] {
        assert!(ignored.is_match(path), "{path}");
    }
    for path in ["src/index.ts", "a/cache", "nested/data", ".git/node_modules", "node_modules/x"] {
        assert!(!ignored.is_match(path), "{path}");
    }
    assert!(Ignored::new(&["src/*.ts".into()]).is_match("src/a.ts"));
    assert!(!Ignored::new(&["src/*.ts".into()]).is_match("src/.a.ts"));
}

#[test]
fn computes_the_base_directory_from_the_context_base_url() {
    // A file URL names a drive on Windows; a POSIX path there has none.
    let (url, root, cwd) = if cfg!(windows) {
        ("file:///C:/p/profiles/x/cordis.yml", "C:\\p\\profiles\\x", "C:\\cwd")
    } else {
        ("file:///p/profiles/x/cordis.yml", "/p/profiles/x", "/cwd")
    };
    let url = Some(url);
    assert_eq!(base_dir_of(url, None, cwd).unwrap(), PathBuf::from(root));
    assert_eq!(base_dir_of(url, Some("src"), cwd).unwrap(), PathBuf::from(root).join("src"));
    assert_eq!(base_dir_of(None, None, cwd).unwrap(), PathBuf::from(cwd));
    assert_eq!(base_dir_of(Some("https://x/cordis.yml"), None, cwd).unwrap_err(), "The URL must be of scheme file: https://x/");
    if cfg!(windows) {
        assert_eq!(base_dir_of(Some("file:///p/cordis.yml"), None, cwd).unwrap_err(), "File URL path must be absolute");
    }
}

#[tokio::test(start_paused = true)]
async fn announces_changed_files_below_module_roots_after_the_debounce() {
    let dir = tempdir("hmr-modules-");
    let real = dunce::canonicalize(dir.path()).unwrap();
    std::fs::create_dir_all(real.join("src")).unwrap();
    std::fs::create_dir_all(real.join("node_modules/dep")).unwrap();
    std::fs::write(real.join("src/a.ts"), "1").unwrap();
    std::fs::write(real.join("node_modules/dep/index.js"), "1").unwrap();
    let h = harness(&real, json!({ "root": ["."], "debounce": 50 }), None, None);
    h.hmr.watch_modules().await.unwrap();
    std::fs::write(real.join("src/a.ts"), "22").unwrap();
    std::fs::write(real.join("node_modules/dep/index.js"), "22").unwrap();
    std::fs::write(real.join("src/new.ts"), "1").unwrap();
    eventually(|| !h.changes.lock().unwrap().is_empty(), "module change").await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert_eq!(*h.changes.lock().unwrap(), [path_to_file_url(&real.join("src/a.ts"))]);
    h.hmr.close().await;
}

// ---- the transaction follows its async context (coordination.spec.ts:103, watch-config.ts:100) ----

#[derive(Default)]
struct Ready(Mutex<Option<Box<dyn FnOnce() + Send>>>);

impl AppReady for Ready {
    fn on_ready(&self, listener: Box<dyn FnOnce() + Send>) -> Box<dyn FnOnce() + Send> {
        *self.0.lock().unwrap() = Some(listener);
        Box::new(|| {})
    }
}

struct Projection(Value);

impl ServiceBridge for Projection {
    fn project(&self) -> Option<Value> {
        Some(self.0.clone())
    }
}

#[tokio::test]
async fn disposes_the_plugin_from_inside_its_own_transaction_through_the_fiber() {
    use crate::plugin_host::{context::Scope, Root, RootFacts};
    let home_dir = tempdir("hmr-fiber-");
    let home = dunce::canonicalize(home_dir.path()).unwrap();
    let dir = home.join("profiles/test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("package.json"), r#"{"dsh":{"profile":{"bundles":[]}}}"#).unwrap();
    let patch = dir.join("cordis.patch.yml");
    std::fs::write(&patch, "- id: probe\n  config: { value: initial }\n").unwrap();
    let ctx = Root::new(RootFacts {
        home: home.clone(),
        cwd: home.to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    ctx.provide("loader", Arc::new(()), None).unwrap();
    let recomposer: Arc<dyn Recomposer> = Arc::new(Recording::default());
    ctx.provide(RECOMPOSER_SERVICE, Arc::new(RecomposerService(recomposer)), None).unwrap();
    let facts = json!({
        "dir": dir, "patchPath": patch, "home": home, "overlayPaths": [], "startedBundles": [],
    });
    ctx.provide("profileContext", Arc::new(()), Some(Arc::new(Projection(facts)))).unwrap();
    let ready = Arc::new(Ready::default());
    ctx.provide(APP_READY_SERVICE, Arc::new(AppReadyService(ready.clone())), None).unwrap();
    let config = json!({ "root": [], "awaitWriteFinish": false, "interval": 20 });
    let fiber = ctx.plugin(Arc::new(HmrPlugin), config, Scope::default()).unwrap();
    let mut hmr = None;
    for _ in 0..200 {
        hmr = ctx.get::<Hmr>(SERVICE);
        if hmr.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let hmr = hmr.expect("hmr was not provided").as_ref().clone();
    let commit = ready.0.lock().unwrap().take().unwrap();
    commit();
    drain(&hmr).await.unwrap();
    let (owner, unloading) = (ctx.clone(), fiber.clone());
    let edited = patch.clone();
    let inside = hmr.run_exclusive(move || async move {
        // A profile edit arrives while this operation holds the queue, so its
        // refresh is running and waits behind the operation.
        std::fs::write(&edited, "- id: probe\n  config: { value: during-the-transaction }\n").unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        unloading.stop_and_settle(&owner).await;
        Ok::<(), String>(())
    });
    let outcome = tokio::time::timeout(Duration::from_secs(10), inside).await;
    assert!(outcome.is_ok(), "disposing from inside the transaction waited on itself");
    outcome.unwrap().unwrap();
    assert!(ctx.get::<Hmr>(SERVICE).is_none());
    assert_eq!(drain(&hmr).await.unwrap_err(), "HMR is disposed");
}

/// A profile HMR fiber whose initial-scan reload is queued: the
/// recorder, the readiness listener, the fiber and the service.
async fn queued_profile_fiber(
    home: &Path,
) -> (crate::plugin_host::Context, Arc<Recording>, Arc<Ready>, Arc<crate::plugin_host::fiber::Fiber>, Hmr) {
    use crate::plugin_host::{context::Scope, Root, RootFacts};
    let dir = home.join("profiles/test");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("package.json"), r#"{"dsh":{"profile":{"bundles":[]}}}"#).unwrap();
    let patch = dir.join("cordis.patch.yml");
    std::fs::write(&patch, "- id: probe\n  config: { value: initial }\n").unwrap();
    let ctx = Root::new(RootFacts {
        home: home.to_path_buf(),
        cwd: home.to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    ctx.provide("loader", Arc::new(()), None).unwrap();
    let recording = Arc::new(Recording::default());
    let recomposer: Arc<dyn Recomposer> = recording.clone();
    ctx.provide(RECOMPOSER_SERVICE, Arc::new(RecomposerService(recomposer)), None).unwrap();
    let facts = json!({
        "dir": dir, "patchPath": patch, "home": home, "overlayPaths": [], "startedBundles": [],
    });
    ctx.provide("profileContext", Arc::new(()), Some(Arc::new(Projection(facts)))).unwrap();
    let ready = Arc::new(Ready::default());
    ctx.provide(APP_READY_SERVICE, Arc::new(AppReadyService(ready.clone())), None).unwrap();
    let config = json!({ "root": [], "awaitWriteFinish": false, "interval": 20 });
    let fiber = ctx.plugin(Arc::new(HmrPlugin), config, Scope::default()).unwrap();
    let mut hmr = None;
    for _ in 0..200 {
        hmr = ctx.get::<Hmr>(SERVICE);
        if hmr.is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let hmr = hmr.expect("hmr was not provided").as_ref().clone();
    // The initial `add` of the existing patch and manifest queue their reloads.
    tokio::time::sleep(Duration::from_millis(100)).await;
    (ctx, recording, ready, fiber, hmr)
}

/// Ask B6 (desktop-spine2 SF): unloading a profile HMR whose application
/// never became ready does not wait forever for the reloads queued behind
/// readiness; they are cancelled (cordis starts the readiness disposer
/// together with the watch disposers).
#[tokio::test]
async fn unloads_before_readiness_without_waiting_for_queued_reloads() {
    let home_dir = tempdir("hmr-unready-");
    let home = dunce::canonicalize(home_dir.path()).unwrap();
    let (ctx, recording, _ready, fiber, hmr) = queued_profile_fiber(&home).await;
    let unload = tokio::time::timeout(Duration::from_secs(10), fiber.stop_and_settle(&ctx)).await;
    assert!(unload.is_ok(), "the unload waited for a reload queued behind readiness");
    assert!(recording.recomposed.lock().unwrap().is_empty());
    assert_eq!(drain(&hmr).await.unwrap_err(), "HMR is disposed");
}

/// Ask B6 (desktop root mount test): readiness releases the queued
/// initial reload, and the root unloads before that reload ran; it does not
/// recompose the unloading root (which restarted every row and reported
/// "service ... is already provided").
#[tokio::test]
async fn a_reload_released_by_readiness_does_not_run_once_the_unload_began() {
    let home_dir = tempdir("hmr-quit-");
    let home = dunce::canonicalize(home_dir.path()).unwrap();
    let (ctx, recording, ready, fiber, _hmr) = queued_profile_fiber(&home).await;
    let commit = ready.0.lock().unwrap().take().unwrap();
    commit();
    // No await between readiness and the unload, as in a quick quit.
    fiber.stop(&ctx);
    let settled = tokio::time::timeout(Duration::from_secs(10), ctx.root().settle()).await;
    assert!(settled.is_ok(), "the unload did not settle");
    assert!(recording.recomposed.lock().unwrap().is_empty(), "recomposed while unloading");
}

#[tokio::test]
async fn rejects_a_continuation_of_the_operation_as_nested() {
    let dir = tempdir("hmr-coord-");
    let h = harness(dir.path(), json!({ "root": [] }), None, None);
    let hmr = h.hmr.clone();
    let nested = h
        .hmr
        .run_exclusive(move || async move {
            let continuation = crate::plugin_host::Invocation::spawn(async move {
                hmr.run_exclusive(|| async { Ok::<(), String>(()) }).await
            });
            Ok::<_, String>(continuation.await.unwrap())
        })
        .await
        .unwrap();
    assert_eq!(nested.unwrap_err(), "HMR transactions cannot be nested");
}

#[tokio::test]
async fn records_modules_the_recomposition_loads() {
    let recording = Recording { loaded: Mutex::new(Some(vec![])), ..Recording::default() };
    let f = profile_fixture(&[], recording, |_| {}).await;
    f.started().await;
    let module = f.dir.join("node_modules/fresh/index.mjs");
    std::fs::create_dir_all(module.parent().unwrap()).unwrap();
    std::fs::write(&module, "export default 1\n").unwrap();
    let url = path_to_file_url(&dunce::canonicalize(&module).unwrap());
    f.recording.loads.lock().unwrap().push(url);
    assert_eq!(reconcile(&f.h.hmr, vec![]).await.unwrap(), ProfileReconciliation::default());
    // Recorded after the recomposition, so unchanged since: not stale.
    assert_eq!(reconcile(&f.h.hmr, vec![]).await.unwrap(), ProfileReconciliation::default());
}

#[cfg(unix)]
#[tokio::test(start_paused = true)]
async fn announces_a_module_replaced_with_the_same_size_and_time() {
    let dir = tempdir("hmr-modules-ino-");
    let real = dunce::canonicalize(dir.path()).unwrap();
    let file = real.join("a.ts");
    let stamp = |path: &Path| {
        let time = std::time::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
        let times = std::fs::FileTimes::new().set_modified(time).set_accessed(time);
        std::fs::File::options().write(true).open(path).unwrap().set_times(times).unwrap();
    };
    std::fs::write(&file, "one").unwrap();
    stamp(&file);
    let h = harness(&real, json!({ "root": ["."], "debounce": 0, "ignored": [] }), None, None);
    h.hmr.watch_modules().await.unwrap();
    let tmp = real.join("a.ts.new");
    std::fs::write(&tmp, "two").unwrap();
    stamp(&tmp);
    std::fs::rename(&tmp, &file).unwrap();
    eventually(|| !h.changes.lock().unwrap().is_empty(), "inode change").await;
    assert_eq!(*h.changes.lock().unwrap(), [path_to_file_url(&file)]);
    h.hmr.close().await;
}

// ---- the Recomposer over the live Loader (spine ask 51) ----

struct ProbeCatalog;

struct Probe;

impl Plugin for Probe {
    fn name(&self) -> &str {
        "probe"
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let value = config["value"].as_str().unwrap_or_default().to_owned();
        ctx.provide("profileProbe", Arc::new(value), None)?;
        Ok(())
    }
}

impl crate::plugin_host::loader::Catalog for ProbeCatalog {
    fn resolve(&self, _ctx: &Context, name: &str) -> Result<Arc<dyn Plugin>, String> {
        match name {
            "probe" => Ok(Arc::new(Probe)),
            other => Err(format!("package {other} has no runtime in this build")),
        }
    }
}

#[tokio::test]
async fn applies_profile_changes_to_the_live_loader() {
    use crate::plugin_host::loader::LiveLoader;
    use crate::plugin_host::{Root, RootFacts};
    let f = profile_fixture(&[], Recording::default(), |_| {}).await;
    let ctx = Root::new(RootFacts {
        home: f.home.clone(),
        cwd: f.home.to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let rows = |value: &str| vec![json!({ "id": "probe", "name": "probe", "config": { "value": value } })];
    let (loader, _) = LiveLoader::mount(&ctx, &rows("initial"), Arc::new(ProbeCatalog), None);
    let probe = || ctx.get::<String>("profileProbe").map(|value| value.as_ref().clone());
    assert_eq!(probe().as_deref(), Some("initial"));
    let current: Arc<Mutex<Vec<Value>>> = Arc::new(Mutex::new(rows("initial")));
    let compose: live::ComposeRows = {
        let current = current.clone();
        Arc::new(move |_profile: &ProfileFacts| Ok(current.lock().unwrap().clone()))
    };
    let recomposer: Arc<dyn Recomposer> = Arc::new(live::LiveRecomposer::native(loader.clone(), compose));
    let h = harness(&f.dir, json!({ "root": [] }), Some(f.profile.clone()), Some(recomposer));
    *current.lock().unwrap() = rows("edited");
    let result = reconcile(&h.hmr, vec![]).await.unwrap();
    assert_eq!(result, ProfileReconciliation::default());
    assert_eq!(probe().as_deref(), Some("edited"));
    // A required entry the profile no longer starts is a warning; rows without
    // a runtime are reported too.
    *current.lock().unwrap() = vec![json!({ "id": "other", "name": "missing-package" })];
    let result = reconcile(&h.hmr, vec!["include:probe".into()]).await.unwrap();
    assert_eq!(probe(), None);
    assert_eq!(result.restart_reason, None);
    assert_eq!(
        result.warnings,
        [
            "not started: other (missing-package): package missing-package has no runtime in this build".to_owned(),
            "include:probe is not in the profile".to_owned(),
        ]
    );
}
