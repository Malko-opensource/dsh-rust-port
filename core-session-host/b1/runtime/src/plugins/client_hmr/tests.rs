//! Cases of packages/client/hmr/tests/{plugin-events,node-half}.host.spec.ts.
use super::*;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

fn scratch() -> PathBuf {
    let dir = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"))
        .join("hmr-tests");
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn graph(rev: &str, config: &str) -> Value {
    json!({ "rev": rev, "entries": [{ "id": "a", "url": "a.js", "rev": rev, "config": { "value": config } }], "batches": [] })
}

type Listeners<T> = Arc<Mutex<Vec<(u64, Arc<T>)>>>;

/// Structural fake over a mutable id → bundle-path table.
#[derive(Default)]
struct Fake {
    current: Mutex<Value>,
    rows: Mutex<indexmap::IndexMap<String, PathBuf>>,
    baselines: Mutex<HashMap<String, ClientArtifactBaseline>>,
    graph_listeners: Listeners<dyn Fn() + Send + Sync>,
    rebuilt_listeners: Listeners<dyn Fn(&str, &str) + Send + Sync>,
    rebuilt_calls: Mutex<Vec<String>>,
    next_id: std::sync::atomic::AtomicU64,
    before_graph_read: Mutex<Option<Box<dyn FnMut() + Send>>>,
    rebuilt_result: Mutex<Option<Box<dyn FnMut(&str) -> Result<String, ModuleError> + Send>>>,
}

fn baseline_of(path: &Path) -> ClientArtifactBaseline {
    let stat = bundle_stat(path).unwrap();
    ClientArtifactBaseline { path: path.to_path_buf(), mtime_ms: stat.mtime_ms, ctime_ms: stat.ctime_ms, size: stat.size }
}

impl Fake {
    fn with_rows(rows: &[(&str, &Path)]) -> Arc<Self> {
        let fake = Fake { current: Mutex::new(graph("g1", "configured")), ..Fake::default() };
        for (id, path) in rows {
            fake.rows.lock().unwrap().insert((*id).to_owned(), path.to_path_buf());
            fake.baselines.lock().unwrap().insert((*id).to_owned(), baseline_of(path));
        }
        Arc::new(fake)
    }
    fn fire_graph_changed(&self) {
        let listeners: Vec<_> = self.graph_listeners.lock().unwrap().iter().map(|(_, l)| l.clone()).collect();
        for listener in listeners {
            listener();
        }
    }
    fn set_graph(&self, next: Value) {
        *self.current.lock().unwrap() = next;
        self.fire_graph_changed();
    }
    fn fire_rebuilt(&self, id: &str, rev: &str) {
        let listeners: Vec<_> = self.rebuilt_listeners.lock().unwrap().iter().map(|(_, l)| l.clone()).collect();
        for listener in listeners {
            listener(id, rev);
        }
    }
    fn listeners(&self) -> usize {
        self.graph_listeners.lock().unwrap().len() + self.rebuilt_listeners.lock().unwrap().len()
    }
    fn calls(&self) -> Vec<String> {
        self.rebuilt_calls.lock().unwrap().clone()
    }
}

impl ClientModules for Fake {
    fn graph(&self) -> Value {
        if let Some(hook) = self.before_graph_read.lock().unwrap().as_mut() {
            hook();
        }
        let rows = self.rows.lock().unwrap();
        if rows.is_empty() {
            return self.current.lock().unwrap().clone();
        }
        let entries: Vec<Value> =
            rows.keys().map(|id| json!({ "id": id, "url": format!("plugins/??{id}/client.js&rev=r"), "rev": "r" })).collect();
        json!({ "rev": "r", "entries": entries, "batches": [] })
    }
    fn graph_for(&self, principal: Option<&Value>) -> Value {
        let current = self.current.lock().unwrap().clone();
        match principal {
            None => current,
            Some(_) => graph(current["rev"].as_str().unwrap(), "default"),
        }
    }
    fn artifact_baseline(&self, id: &str) -> Option<ClientArtifactBaseline> {
        let path = self.rows.lock().unwrap().get(id).cloned()?;
        let mut baselines = self.baselines.lock().unwrap();
        let baseline = baselines.entry(id.to_owned()).or_insert_with(|| baseline_of(&path));
        if baseline.path != path {
            *baseline = baseline_of(&path);
        }
        Some(baseline.clone())
    }
    fn rebuilt(&self, id: &str) -> Result<String, ModuleError> {
        self.rebuilt_calls.lock().unwrap().push(id.to_owned());
        match self.rebuilt_result.lock().unwrap().as_mut() {
            Some(result) => result(id),
            None => Ok("r2".into()),
        }
    }
    fn on_graph_changed(&self, listener: Arc<dyn Fn() + Send + Sync>) -> Unsubscribe {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        self.graph_listeners.lock().unwrap().push((id, listener));
        let listeners = self.graph_listeners.clone();
        Box::new(move || listeners.lock().unwrap().retain(|(other, _)| *other != id))
    }
    fn on_rebuilt(&self, listener: Arc<dyn Fn(&str, &str) + Send + Sync>) -> Unsubscribe {
        let id = self.next_id.fetch_add(1, Ordering::SeqCst);
        self.rebuilt_listeners.lock().unwrap().push((id, listener));
        let listeners = self.rebuilt_listeners.clone();
        Box::new(move || listeners.lock().unwrap().retain(|(other, _)| *other != id))
    }
}

fn signal() -> (tokio::sync::watch::Sender<bool>, Signal) {
    tokio::sync::watch::channel(false)
}

async fn take(stream: &mut FollowStream, count: usize) -> Vec<Value> {
    let mut frames = Vec::new();
    for _ in 0..count {
        match stream.next().await.unwrap() {
            Some(frame) => frames.push(frame),
            None => break,
        }
    }
    frames
}

// ---- plugin-events.host.spec.ts ----

#[tokio::test]
async fn sends_a_baseline_then_graph_and_rebuilt_increments_in_order() {
    let fake = Fake::with_rows(&[]);
    let events = PluginEvents::new(fake.clone());
    let _detach = events.attach();
    let (abort, signal) = signal();
    let mut stream = events.follow(None, signal);
    assert_eq!(take(&mut stream, 1).await, [json!({ "type": "baseline", "graph": graph("g1", "configured") })]);
    fake.set_graph(graph("g2", "configured"));
    fake.fire_rebuilt("a", "r2");
    assert_eq!(
        take(&mut stream, 2).await,
        [json!({ "type": "graph", "graph": graph("g2", "configured") }), json!({ "type": "rebuilt", "id": "a", "rev": "r2" })]
    );
    abort.send(true).unwrap();
    assert_eq!(stream.next().await.unwrap(), None);
}

#[tokio::test]
async fn ends_open_streams_and_releases_its_listeners_when_unloaded() {
    let fake = Fake::with_rows(&[]);
    let events = PluginEvents::new(fake.clone());
    let detach = events.attach();
    let (_abort, signal) = signal();
    let mut stream = events.follow(None, signal);
    take(&mut stream, 1).await;
    let pending = tokio::spawn(async move { stream.next().await });
    tokio::task::yield_now().await;
    detach();
    assert_eq!(pending.await.unwrap().unwrap(), None);
    assert_eq!(fake.listeners(), 0);
}

#[tokio::test]
async fn rejects_a_follow_whose_signal_is_already_aborted() {
    let fake = Fake::with_rows(&[]);
    let events = PluginEvents::new(fake.clone());
    let (abort, signal) = signal();
    abort.send(true).unwrap();
    assert!(events.follow(None, signal).next().await.is_err());
}

#[tokio::test]
async fn sends_a_non_owner_peer_the_graph_with_schema_defaults_while_the_owner_receives_configured_values() {
    let fake = Fake::with_rows(&[]);
    let events = PluginEvents::new(fake.clone());
    let _detach = events.attach();
    let (abort, signal) = signal();
    let mut owner = events.follow(None, signal.clone());
    let mut viewer = events.follow(Some(json!({ "kind": "viewer" })), signal);
    assert_eq!(take(&mut owner, 1).await, [json!({ "type": "baseline", "graph": graph("g1", "configured") })]);
    assert_eq!(take(&mut viewer, 1).await, [json!({ "type": "baseline", "graph": graph("g1", "default") })]);
    fake.set_graph(graph("g2", "configured"));
    fake.fire_rebuilt("a", "r2");
    let rebuilt = json!({ "type": "rebuilt", "id": "a", "rev": "r2" });
    assert_eq!(take(&mut owner, 2).await, [json!({ "type": "graph", "graph": graph("g2", "configured") }), rebuilt.clone()]);
    assert_eq!(take(&mut viewer, 2).await, [json!({ "type": "graph", "graph": graph("g2", "default") }), rebuilt]);
    abort.send(true).unwrap();
}

// ---- node-half.host.spec.ts (one poll() per interval) ----

fn tempdir() -> tempfile::TempDir {
    tempfile::Builder::new().prefix("dsh-hmr-").tempdir_in(scratch()).unwrap()
}

fn watches(fake: &Arc<Fake>) -> (Arc<BundleWatches>, Arc<Mutex<Vec<String>>>) {
    let warns: Arc<Mutex<Vec<String>>> = Arc::default();
    let sink = warns.clone();
    let watches = BundleWatches::new(fake.clone(), Arc::new(move |line| sink.lock().unwrap().push(line)));
    watches.sync();
    let subscribed = Arc::downgrade(&watches);
    std::mem::forget(fake.on_graph_changed(Arc::new(move || {
        if let Some(watches) = subscribed.upgrade() {
            watches.sync();
        }
    })));
    (watches, warns)
}

/// Let the clock move past stat granularity.
fn tick() {
    std::thread::sleep(Duration::from_millis(20));
}

#[cfg(unix)]
fn set_times(path: &Path, seconds: i64) {
    let time = std::fs::FileTimes::new()
        .set_modified(std::time::UNIX_EPOCH + Duration::from_secs(seconds as u64))
        .set_accessed(std::time::UNIX_EPOCH + Duration::from_secs(seconds as u64));
    std::fs::File::options().write(true).open(path).unwrap().set_times(time).unwrap();
}

#[test]
fn watches_graph_bundles_ignores_map_only_changes_and_unwatches_on_clear() {
    let dir = tempdir();
    let bundle = dir.path().join("a.js");
    std::fs::write(&bundle, "v1").unwrap();
    let fake = Fake::with_rows(&[("pkg-a", &bundle)]);
    let (watches, _) = watches(&fake);
    assert!(fake.calls().is_empty());
    tick();
    std::fs::write(&bundle, "v2-longer").unwrap();
    watches.poll();
    assert_eq!(fake.calls(), ["pkg-a"]);
    fake.rebuilt_calls.lock().unwrap().clear();
    tick();
    std::fs::write(dir.path().join("a.js.map"), r#"{"version":3}"#).unwrap();
    watches.poll();
    assert!(fake.calls().is_empty());
    std::fs::write(&bundle, "v3-even-longer").unwrap();
    watches.poll();
    assert_eq!(fake.calls(), ["pkg-a"]);
    watches.clear();
    fake.rebuilt_calls.lock().unwrap().clear();
    std::fs::write(&bundle, "v4-after-dispose").unwrap();
    watches.poll();
    assert!(fake.calls().is_empty());
}

#[test]
fn follows_graph_changes_rows_added_after_activation_get_watched() {
    let dir = tempdir();
    let early = dir.path().join("early.js");
    let late = dir.path().join("late.js");
    std::fs::write(&early, "v1").unwrap();
    let fake = Fake::with_rows(&[("pkg-early", &early)]);
    let (watches, _) = watches(&fake);
    std::fs::write(&late, "v1").unwrap();
    fake.rows.lock().unwrap().insert("pkg-late".into(), late.clone());
    fake.fire_graph_changed();
    assert!(fake.calls().is_empty());
    tick();
    std::fs::write(&late, "v2-longer").unwrap();
    watches.poll();
    assert_eq!(fake.calls(), ["pkg-late"]);
    fake.rows.lock().unwrap().shift_remove("pkg-late");
    fake.fire_graph_changed();
    fake.rebuilt_calls.lock().unwrap().clear();
    std::fs::write(&late, "v3-even-longer").unwrap();
    watches.poll();
    assert!(fake.calls().is_empty());
}

#[test]
fn publishes_only_a_row_changed_between_its_startup_snapshot_and_watch_installation() {
    let dir = tempdir();
    let bundle = dir.path().join("construction.js");
    std::fs::write(&bundle, "v1").unwrap();
    let fake = Fake::with_rows(&[("pkg-a", &bundle)]);
    let mut rewrite = true;
    let path = bundle.clone();
    *fake.before_graph_read.lock().unwrap() = Some(Box::new(move || {
        if rewrite {
            rewrite = false;
            std::fs::write(&path, "v2-written-during-watch-construction").unwrap();
        }
    }));
    let (watches, _) = watches(&fake);
    assert_eq!(fake.calls(), ["pkg-a"]);
    fake.rebuilt_calls.lock().unwrap().clear();
    watches.poll();
    watches.poll();
    assert!(fake.calls().is_empty());
}

#[cfg(unix)]
#[test]
fn publishes_a_ctime_change_when_a_rewrite_preserves_mtime_and_size() {
    let dir = tempdir();
    let bundle = dir.path().join("preserved-mtime.js");
    std::fs::write(&bundle, "seed").unwrap();
    set_times(&bundle, 1_600_000_000);
    let baseline = bundle_stat(&bundle).unwrap();
    let fake = Fake::with_rows(&[("pkg-a", &bundle)]);
    let (watches, _) = watches(&fake);
    assert!(fake.calls().is_empty());
    loop {
        tick();
        std::fs::write(&bundle, "next").unwrap();
        set_times(&bundle, 1_600_000_000);
        if bundle_stat(&bundle).unwrap().ctime_ms != baseline.ctime_ms {
            break;
        }
    }
    let now = bundle_stat(&bundle).unwrap();
    assert_eq!((now.mtime_ms, now.size), (baseline.mtime_ms, baseline.size));
    watches.poll();
    assert_eq!(fake.calls(), ["pkg-a"]);
}

#[cfg(unix)]
#[test]
fn publishes_a_reappearing_bundle_with_restored_mtime_and_size() {
    let dir = tempdir();
    let bundle = dir.path().join("replace.js");
    std::fs::write(&bundle, "seed").unwrap();
    set_times(&bundle, 1_600_000_000);
    let baseline = bundle_stat(&bundle).unwrap();
    let fake = Fake::with_rows(&[("pkg-a", &bundle)]);
    let (watches, _) = watches(&fake);
    std::fs::remove_file(&bundle).unwrap();
    watches.poll();
    std::fs::write(&bundle, "x".repeat(baseline.size as usize)).unwrap();
    set_times(&bundle, 1_600_000_000);
    let restored = bundle_stat(&bundle).unwrap();
    assert_eq!((restored.mtime_ms, restored.size), (baseline.mtime_ms, baseline.size));
    watches.poll();
    assert_eq!(fake.calls(), ["pkg-a"]);
}

#[test]
fn retains_a_dirty_baseline_when_catch_up_publication_races_a_rename() {
    let dir = tempdir();
    let bundle = dir.path().join("rename.js");
    std::fs::write(&bundle, "v1").unwrap();
    let fake = Fake::with_rows(&[("pkg-a", &bundle)]);
    let first = Arc::new(AtomicBool::new(true));
    {
        let (first, path) = (first.clone(), bundle.clone());
        *fake.before_graph_read.lock().unwrap() = Some(Box::new(move || {
            if first.load(Ordering::SeqCst) {
                std::fs::write(&path, "v2-written-during-watch-construction").unwrap();
            }
        }));
    }
    {
        let first = first.clone();
        *fake.rebuilt_result.lock().unwrap() = Some(Box::new(move |_| {
            if !first.swap(false, Ordering::SeqCst) {
                return Ok("r2".into());
            }
            Err(ModuleError { code: Some("ENOENT".into()), message: "bundle renamed".into() })
        }));
    }
    let (watches, warns) = watches(&fake);
    watches.poll();
    assert_eq!(fake.calls(), ["pkg-a", "pkg-a"]);
    assert!(warns.lock().unwrap().is_empty());
}

#[test]
fn parses_the_poll_interval() {
    assert_eq!(poll_interval(&json!({})).unwrap(), Duration::from_millis(500));
    assert_eq!(poll_interval(&json!({ "pollIntervalMs": 20 })).unwrap(), Duration::from_millis(20));
    assert!(poll_interval(&json!({ "pollIntervalMs": 0 })).is_err());
    assert!(poll_interval(&json!({ "pollIntervalMs": 1.5 })).is_err());
}
