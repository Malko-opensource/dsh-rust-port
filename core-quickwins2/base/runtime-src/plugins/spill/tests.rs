//! Cases of packages/spill/*/tests: the seam contract (spill
//! service.spec.ts), the local backend and its sweep (spill-local
//! spill-local.spec.ts, loader-composition.spec.ts), and the policy
//! (spill-policy notice/retention/spill-policy specs). Policy outcomes are
//! the original's, recorded in Node by driving its `tools/post-execute`
//! listener with a stub store (`testdata/policy-expected.json`).
use super::cleanup::{discover_default_roots, gather_sweep_roots, sweep_spill_roots, SweepRoot};
use super::interim_host::{PostToolDecision, ToolExecution};
use super::local::{self, LocalConfig, SweepSeams};
use super::policy::{self, PolicyEnv};
use super::retention::retain_content;
use super::*;
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::{never, AgentHandle, AgentStatusKind};
use crate::plugin_host::registries::tools::ToolOutcome;
use crate::plugin_host::{Context, FiberState, Root, RootFacts};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime};

const CHECKS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/target/test-scratch");
const DAY_MS: f64 = 24.0 * 60.0 * 60.0 * 1000.0;

fn scratch(prefix: &str) -> tempfile::TempDir {
    std::fs::create_dir_all(CHECKS).unwrap();
    tempfile::Builder::new().prefix(prefix).tempdir_in(CHECKS).unwrap()
}

fn root_ctx(dir: &Path) -> Context {
    Root::new(RootFacts {
        home: dir.to_path_buf(),
        cwd: dir.to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    })
}

fn request(content: &str) -> SaveTextSpill {
    SaveTextSpill {
        owner: SpillOwner {
            session_id: "sess-1".into(),
        },
        source: SpillSource::Tool {
            tool_name: "web_fetch".into(),
            call_id: "call-1".into(),
            label: "result".into(),
        },
        suggested_name: "web_fetch.txt".into(),
        content: content.into(),
    }
}

/// Write `content` with an mtime `age_days` in the past.
fn write_aged(path: &Path, content: &str, age_days: f64) {
    std::fs::write(path, content).unwrap();
    let when = SystemTime::now() - Duration::from_secs_f64(age_days * DAY_MS / 1000.0);
    std::fs::File::options()
        .write(true)
        .open(path)
        .unwrap()
        .set_modified(when)
        .unwrap();
}

fn s(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

fn active(path: &Path) -> SweepRoot {
    SweepRoot {
        path: path.to_path_buf(),
        prune_when_empty: false,
    }
}

fn cutoff_days(days: f64) -> f64 {
    crate::plugins::now_ms() as f64 - days * DAY_MS
}

fn warnings() -> (Arc<Mutex<Vec<String>>>, impl Fn(&str) + Sync) {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sink = seen.clone();
    (seen, move |message: &str| sink.lock().unwrap().push(message.to_owned()))
}

// --- spill/tests/service.spec.ts ---

struct StubStore {
    last: Mutex<Option<SaveTextSpill>>,
    saves: Mutex<Vec<SaveTextSpill>>,
    fail: bool,
}

impl StubStore {
    fn new(fail: bool) -> Arc<Self> {
        Arc::new(Self {
            last: Mutex::default(),
            saves: Mutex::default(),
            fail,
        })
    }
}

impl SpillStore for StubStore {
    fn save_text(&self, input: SaveTextSpill) -> BoxFuture<'static, Result<SpillRef, String>> {
        if self.fail {
            return Box::pin(async { Err("Error: disk full".to_owned()) });
        }
        *self.last.lock().unwrap() = Some(input.clone());
        self.saves.lock().unwrap().push(input.clone());
        Box::pin(async move {
            Ok(SpillRef {
                locator: format!("/stub/{}", input.suggested_name),
                bytes: input.content.len() as u64,
                retrieval_hint: "Use the stub reader.".into(),
            })
        })
    }
}

struct StubPlugin(Arc<StubStore>);
impl crate::plugin_host::Plugin for StubPlugin {
    fn name(&self) -> &str {
        "stub-spill"
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        provide(ctx, self.0.clone()).map(drop)
    }
}

#[tokio::test]
async fn seam_registers_as_spill_store_and_saves_text() {
    let dir = scratch("seam-");
    let ctx = root_ctx(dir.path());
    let stub = StubStore::new(false);
    let fiber = ctx
        .plugin(Arc::new(StubPlugin(stub.clone())), Value::Null, Scope::default())
        .unwrap();
    assert_eq!(fiber.state(), FiberState::Active);
    let store = spill_store(&ctx).expect("spillStore");
    let saved = store.save_text(request("hello")).await.unwrap();
    assert_eq!(
        saved,
        SpillRef {
            locator: "/stub/web_fetch.txt".into(),
            bytes: 5,
            retrieval_hint: "Use the stub reader.".into()
        }
    );
    assert_eq!(stub.last.lock().unwrap().as_ref().unwrap().content, "hello");
    // The JavaScript bridge answers saveText with the same JSON shape.
    let bridge = ctx.bridge(SERVICE).expect("bridge");
    let value = bridge
        .call(
            ctx.clone(),
            "saveText".into(),
            vec![json!({"owner": {"sessionId": "s1"}, "source": {"kind": "tool", "toolName": "web_fetch", "callId": "c1", "label": "result"}, "suggestedName": "web_fetch.txt", "content": "hello"})],
        )
        .await
        .unwrap();
    assert_eq!(
        value,
        json!({"locator": "/stub/web_fetch.txt", "bytes": 5, "retrievalHint": "Use the stub reader."})
    );
}

#[test]
fn seam_rejects_a_second_implementation() {
    let dir = scratch("seam-");
    let ctx = root_ctx(dir.path());
    let first = ctx
        .plugin(Arc::new(StubPlugin(StubStore::new(false))), Value::Null, Scope::default())
        .unwrap();
    assert_eq!(first.state(), FiberState::Active);
    let second = ctx
        .plugin(Arc::new(StubPlugin(StubStore::new(false))), Value::Null, Scope::default())
        .unwrap();
    assert_eq!(second.state(), FiberState::Failed);
    assert!(second.error().unwrap().contains("already provided"));
}

#[test]
fn seam_releases_the_service_on_disposal() {
    let dir = scratch("seam-");
    let ctx = root_ctx(dir.path());
    let fiber = ctx
        .plugin(Arc::new(StubPlugin(StubStore::new(false))), Value::Null, Scope::default())
        .unwrap();
    assert!(spill_store(&ctx).is_some());
    fiber.stop(&ctx);
    assert!(spill_store(&ctx).is_none());
}

// --- spill-local: store.ts ---

#[test]
fn session_dir_is_a_stable_per_session_hash_under_the_root() {
    // `join(root, …)`: on Windows `path.win32.join` respells a rooted `/spill`
    // as `\spill`, so the Windows case uses a native absolute root.
    let root = if cfg!(windows) { r"C:\spill" } else { "/spill" };
    let dir = local::session_dir(root, "sess-1");
    assert_eq!(dir, local::session_dir(root, "sess-1"));
    assert_eq!(crate::plugins::fs::paths::dirname(&dir), root);
    let base = crate::plugins::fs::paths::basename(&dir);
    assert!(base.starts_with("session-") && base.len() == 20, "{base}");
    assert!(base[8..].bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
    assert_ne!(local::session_dir(root, "sess-2"), dir);
}

#[test]
fn save_text_file_writes_under_the_session_dir_and_reports_bytes() {
    let root = scratch("dsh-spill-test-");
    let root = s(root.path());
    let saved = local::save_text_file(&root, "sess-1", "r.txt", "héllo").unwrap();
    assert_eq!(std::fs::read_to_string(&saved.path).unwrap(), "héllo");
    assert_eq!(saved.bytes, 6);
    assert_eq!(
        crate::plugins::fs::paths::dirname(&saved.path),
        local::session_dir(&root, "sess-1")
    );
    let base = crate::plugins::fs::paths::basename(&saved.path);
    assert!(base.ends_with("-r.txt") && base.len() == 18, "{base}");
    assert!(base[..12].bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
}

#[test]
fn save_text_file_sanitizes_a_traversal_name_into_one_segment() {
    let root = scratch("dsh-spill-test-");
    let root = s(root.path());
    let saved = local::save_text_file(&root, "sess-1", "../../evil", "x").unwrap();
    assert_eq!(
        crate::plugins::fs::paths::dirname(&saved.path),
        local::session_dir(&root, "sess-1")
    );
    assert!(!saved.path.contains("/.."));
}

#[cfg(unix)]
#[test]
fn save_text_file_uses_owner_only_permissions() {
    use std::os::unix::fs::PermissionsExt;
    let root = scratch("dsh-spill-test-");
    let saved = local::save_text_file(&s(root.path()), "sess-1", "r.txt", "x").unwrap();
    let dir = std::fs::metadata(Path::new(&saved.path).parent().unwrap()).unwrap();
    let file = std::fs::metadata(&saved.path).unwrap();
    assert!(dir.is_dir() && file.is_file());
    assert_eq!(dir.permissions().mode() & 0o777, 0o700);
    assert_eq!(file.permissions().mode() & 0o777, 0o600);
}

#[test]
fn save_text_file_gives_distinct_paths_to_two_saves_of_one_name() {
    let root = scratch("dsh-spill-test-");
    let root = s(root.path());
    let a = local::save_text_file(&root, "sess-1", "r.txt", "a").unwrap();
    let b = local::save_text_file(&root, "sess-1", "r.txt", "b").unwrap();
    assert_ne!(a.path, b.path);
}

#[test]
fn private_root_is_a_stable_absolute_directory() {
    // The root is created once per process and stays empty here, so another
    // process's startup sweep may prune it as an empty prior default root, as
    // it would the original's. Like the original's spec (its own vitest
    // worker), check it in a fresh process right after it is created.
    const CHILD: &str = "PORTED_RUNTIME_SPILL_PRIVATE_ROOT_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "plugins::spill::tests::private_root_is_a_stable_absolute_directory", "--test-threads=1"])
            .env(CHILD, "1")
            .output()
            .unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(output.status.success() && stdout.contains("test result: ok. 1 passed;"), "{stdout}{}", String::from_utf8_lossy(&output.stderr));
        return;
    }
    let first = local::private_root().unwrap();
    assert!(crate::plugins::fs::paths::is_absolute(&first));
    assert_eq!(local::private_root().unwrap(), first);
    assert!(Path::new(&first).is_dir());
    let name = crate::plugins::fs::paths::basename(&first);
    assert!(name.starts_with("dsh-spill-") && name.len() == 16, "{name}");
    // The root itself is private, like `mkdtemp`'s 0700 (any umask only narrows it).
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mode = std::fs::metadata(&first).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode & 0o077, 0, "root mode {mode:o}");
    }
}

// --- spill-local: the service ---

#[test]
fn config_parses_like_the_schemastery_schema() {
    // Messages recorded from the original schema (node/schema-spill.mjs).
    assert_eq!(
        LocalConfig::parse(&json!({"cleanupPeriodDays": -1})).unwrap_err(),
        "$.cleanupPeriodDays expected number >= 0 but got -1"
    );
    assert_eq!(
        LocalConfig::parse(&json!({"cleanupPeriodDays": 1.5})).unwrap_err(),
        "$.cleanupPeriodDays expected number multiple of 1 but got 1.5"
    );
    assert_eq!(
        LocalConfig::parse(&json!({"root": 1})).unwrap_err(),
        "$.root expected string but got 1"
    );
    assert_eq!(
        LocalConfig::parse(&json!({"cleanupPeriodDays": "x"})).unwrap_err(),
        "$.cleanupPeriodDays expected number but got x"
    );
    for empty in [json!({}), Value::Null] {
        assert_eq!(
            LocalConfig::parse(&empty).unwrap(),
            LocalConfig {
                root: None,
                cleanup_period_days: 30.0
            }
        );
    }
}

fn mount_local(ctx: &Context, config: Value, seams: SweepSeams) -> (Arc<crate::plugin_host::Fiber>, Option<Arc<local::LocalSpillStore>>) {
    struct Mount(SweepSeams, Mutex<Option<Arc<local::LocalSpillStore>>>);
    impl crate::plugin_host::Plugin for Mount {
        fn name(&self) -> &str {
            "@deepseek-ai/dsh-spill-local"
        }
        fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
            *self.1.lock().unwrap() = Some(local::mount(ctx, &config, self.0.clone())?);
            Ok(())
        }
    }
    let plugin = Arc::new(Mount(seams, Mutex::default()));
    let fiber = ctx.plugin(plugin.clone(), config, Scope::default()).unwrap();
    let store = plugin.1.lock().unwrap().clone();
    (fiber, store)
}

#[tokio::test]
async fn service_saves_under_the_configured_root() {
    let root = scratch("dsh-spill-test-");
    let root = s(root.path());
    let ctx = root_ctx(Path::new(CHECKS));
    let (fiber, _) = mount_local(&ctx, json!({"root": root, "cleanupPeriodDays": 0}), SweepSeams::default());
    assert_eq!(fiber.state(), FiberState::Active);
    let saved = spill_store(&ctx).unwrap().save_text(request("the full body")).await.unwrap();
    assert_eq!(
        crate::plugins::fs::paths::dirname(&saved.locator),
        local::session_dir(&root, "sess-1")
    );
    assert_eq!(std::fs::read_to_string(&saved.locator).unwrap(), "the full body");
    assert_eq!(saved.bytes, 13);
    assert_eq!(
        saved.retrieval_hint,
        "Use read with offset/limit, or grep this path to search within it."
    );
}

#[test]
fn service_resolves_a_relative_root_and_defaults_to_the_private_root() {
    let ctx = root_ctx(Path::new(CHECKS));
    let (_, store) = mount_local(&ctx, json!({"root": ".", "cleanupPeriodDays": 0}), SweepSeams::default());
    assert!(crate::plugins::fs::paths::is_absolute(&store.unwrap().root));
    let ctx = root_ctx(Path::new(CHECKS));
    let (_, store) = mount_local(&ctx, json!({"cleanupPeriodDays": 0}), SweepSeams::default());
    assert_eq!(store.unwrap().root, local::private_root().unwrap());
}

#[tokio::test]
async fn service_rejects_when_the_root_is_not_writable() {
    let root = scratch("dsh-spill-test-");
    let file = local::save_text_file(&s(root.path()), "s", "f", "x").unwrap().path;
    let ctx = root_ctx(Path::new(CHECKS));
    mount_local(&ctx, json!({"root": file, "cleanupPeriodDays": 0}), SweepSeams::default());
    let error = spill_store(&ctx).unwrap().save_text(request("x")).await.unwrap_err();
    assert!(error.starts_with("Error: ENOTDIR: not a directory, mkdir '"), "{error}");
}

#[test]
fn service_rejects_a_negative_or_fractional_period_at_load() {
    let root = scratch("dsh-spill-test-");
    for days in [json!(-1), json!(1.5)] {
        let ctx = root_ctx(Path::new(CHECKS));
        let (fiber, _) = mount_local(&ctx, json!({"root": s(root.path()), "cleanupPeriodDays": days}), SweepSeams::default());
        assert_eq!(fiber.state(), FiberState::Failed);
    }
}

#[tokio::test]
async fn service_defaults_the_period_to_30_days() {
    let root = scratch("dsh-spill-test-");
    let empty = scratch("dsh-empty-");
    let ctx = root_ctx(Path::new(CHECKS));
    let seams = SweepSeams {
        defaults_base: Some(s(empty.path())),
        gather: None,
    };
    let (fiber, store) = mount_local(&ctx, json!({"root": s(root.path())}), seams);
    fiber.stop(&ctx);
    ctx.root().settle().await;
    assert_eq!(store.unwrap().config.cleanup_period_days, 30.0);
}

#[test]
fn the_default_discovery_base_is_the_os_tmpdir() {
    let tmp = local::node_tmpdir();
    #[cfg(unix)]
    {
        assert!(!tmp.ends_with('/') || tmp == "/");
        // Node reads `TMPDIR`, then `TMP`, then `TEMP`, else `/tmp`.
        let set = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        let expected = set("TMPDIR").or_else(|| set("TMP")).or_else(|| set("TEMP")).unwrap_or_else(|| "/tmp".into());
        assert_eq!(tmp, expected.trim_end_matches('/'));
    }
    // Node reads `TEMP`, then `TMP`, else `%SystemRoot%\temp` (or `%windir%`)
    // on Windows and drops one trailing `\`.
    #[cfg(windows)]
    {
        let set = |name: &str| std::env::var(name).ok().filter(|value| !value.is_empty());
        let expected = set("TEMP").or_else(|| set("TMP")).unwrap_or_else(|| {
            format!("{}\\temp", set("SystemRoot").or_else(|| set("windir")).unwrap_or_default())
        });
        let expected = match expected.strip_suffix('\\') {
            Some(trimmed) if !trimmed.ends_with(':') => trimmed.to_owned(),
            _ => expected,
        };
        assert_eq!(tmp, expected);
    }
}

#[test]
fn a_sweep_failure_reaches_the_warning_sink() {
    let root = scratch("dsh-spill-test-");
    let file = root.path().join("not-a-dir");
    std::fs::write(&file, "x").unwrap();
    let (seen, warn) = warnings();
    let seams = SweepSeams {
        defaults_base: None,
        gather: Some(Arc::new(|root: &Path, _: &(dyn Fn(&str) + Sync)| vec![SweepRoot {
            path: root.to_path_buf(),
            prune_when_empty: false,
        }])),
    };
    local::run_cleanup(&s(&file), 30.0, &seams, &warn);
    assert!(seen.lock().unwrap().iter().any(|m| m.contains("skipped unsafe root")));
}

// --- spill-local: the startup sweep ---

/// The fiber-owned sweep over exactly `roots`, joined by disposal.
async fn run_sweep(root: &Path, roots: Vec<SweepRoot>, days: f64) {
    let ctx = root_ctx(Path::new(CHECKS));
    let seams = SweepSeams {
        defaults_base: None,
        gather: Some(Arc::new(move |_: &Path, _: &(dyn Fn(&str) + Sync)| roots.clone())),
    };
    let (fiber, _) = mount_local(&ctx, json!({"root": s(root), "cleanupPeriodDays": days}), seams);
    assert_eq!(fiber.state(), FiberState::Active);
    fiber.stop(&ctx);
    ctx.root().settle().await;
}

fn session(root: &Path, id: &str) -> PathBuf {
    let dir = PathBuf::from(local::session_dir(&s(root), id));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[tokio::test]
async fn sweep_deletes_expired_files_and_keeps_fresh_ones() {
    let root = scratch("dsh-spill-test-");
    let dir = session(root.path(), "sess-1");
    let old = dir.join("old.txt");
    write_aged(&old, "x", 40.0);
    let fresh = dir.join("fresh.txt");
    write_aged(&fresh, "y", 1.0);
    run_sweep(root.path(), vec![active(root.path())], 30.0).await;
    assert!(!old.exists());
    assert!(fresh.exists());
}

#[test]
fn sweep_keeps_a_file_exactly_at_the_boundary() {
    let root = scratch("dsh-spill-test-");
    let dir = session(root.path(), "sess-1");
    let boundary = dir.join("boundary.txt");
    write_aged(&boundary, "x", 30.0);
    let modified = std::fs::metadata(&boundary).unwrap().modified().unwrap();
    let cutoff = modified.duration_since(std::time::UNIX_EPOCH).unwrap().as_secs_f64() * 1000.0;
    sweep_spill_roots(&[active(root.path())], cutoff, &|_| {});
    assert!(boundary.exists());
}

#[tokio::test]
async fn sweep_disabled_with_a_zero_period() {
    let root = scratch("dsh-spill-test-");
    let dir = session(root.path(), "sess-1");
    let old = dir.join("old.txt");
    write_aged(&old, "x", 400.0);
    run_sweep(root.path(), vec![active(root.path())], 0.0).await;
    assert!(old.exists());
}

#[tokio::test]
async fn sweep_prunes_emptied_active_session_directories() {
    let root = scratch("dsh-spill-test-");
    let emptied = session(root.path(), "emptied");
    let kept = session(root.path(), "kept");
    write_aged(&emptied.join("a.txt"), "x", 40.0);
    write_aged(&kept.join("fresh.txt"), "y", 1.0);
    run_sweep(root.path(), vec![active(root.path())], 30.0).await;
    assert!(!emptied.exists());
    assert!(kept.exists());
}

#[cfg(unix)]
#[tokio::test]
async fn sweep_skips_symlinks_inside_and_non_session_siblings() {
    let root = scratch("dsh-spill-test-");
    let dir = session(root.path(), "sess-1");
    let target = root.path().join("target.txt");
    write_aged(&target, "keep", 40.0);
    let link = dir.join("link.txt");
    std::os::unix::fs::symlink(&target, &link).unwrap();
    let unrelated = root.path().join("not-a-session");
    std::fs::create_dir(&unrelated).unwrap();
    let unrelated_old = unrelated.join("old.txt");
    write_aged(&unrelated_old, "x", 40.0);
    run_sweep(root.path(), vec![active(root.path())], 30.0).await;
    assert!(link.symlink_metadata().is_ok());
    assert!(target.exists());
    assert!(unrelated_old.exists());
}

#[cfg(unix)]
#[tokio::test]
async fn sweep_does_not_follow_a_symlinked_session_directory() {
    let root = scratch("dsh-spill-test-");
    let victim = root.path().join("victim");
    std::fs::create_dir(&victim).unwrap();
    let victim_old = victim.join("old.txt");
    write_aged(&victim_old, "x", 40.0);
    let link = root.path().join(format!("session-{}", "a".repeat(12)));
    std::os::unix::fs::symlink(&victim, &link).unwrap();
    run_sweep(root.path(), vec![active(root.path())], 30.0).await;
    assert!(victim_old.exists());
    assert!(link.symlink_metadata().is_ok());
}

#[cfg(unix)]
#[test]
fn sweep_skips_a_session_directory_writable_by_others() {
    use std::os::unix::fs::PermissionsExt;
    let root = scratch("dsh-spill-test-");
    let dir = session(root.path(), "sess-1");
    let old = dir.join("old.txt");
    write_aged(&old, "x", 40.0);
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o777)).unwrap();
    let (seen, warn) = warnings();
    sweep_spill_roots(&[active(root.path())], crate::plugins::now_ms() as f64, &warn);
    assert!(old.exists());
    assert!(seen.lock().unwrap().iter().any(|m| m.contains("skipped unsafe session directory")));
}

#[tokio::test]
async fn sweep_only_exact_session_names() {
    let root = scratch("dsh-spill-test-");
    let backup = root.path().join("session-backup");
    std::fs::create_dir(&backup).unwrap();
    let backup_old = backup.join("old.txt");
    write_aged(&backup_old, "x", 40.0);
    let short = root.path().join(format!("session-{}", "a".repeat(11)));
    std::fs::create_dir(&short).unwrap();
    let short_old = short.join("old.txt");
    write_aged(&short_old, "x", 40.0);
    let real = session(root.path(), "sess-1");
    let real_old = real.join("old.txt");
    write_aged(&real_old, "x", 40.0);
    run_sweep(root.path(), vec![active(root.path())], 30.0).await;
    assert!(backup_old.exists());
    assert!(short_old.exists());
    assert!(!real_old.exists());
}

#[tokio::test]
async fn sweep_prunes_an_emptied_discovered_root_but_never_the_active_root() {
    let root = scratch("dsh-spill-test-");
    let prior = tempfile::Builder::new().prefix("dsh-spill-").rand_bytes(6).tempdir_in(CHECKS).unwrap();
    let prior_path = prior.path().to_path_buf();
    write_aged(&session(&prior_path, "old-sess").join("old.txt"), "x", 40.0);
    let active_dir = session(root.path(), "sess-1");
    write_aged(&active_dir.join("old.txt"), "x", 40.0);
    run_sweep(
        root.path(),
        vec![
            SweepRoot {
                path: prior_path.clone(),
                prune_when_empty: true,
            },
            active(root.path()),
        ],
        30.0,
    )
    .await;
    assert!(!prior_path.exists());
    assert!(root.path().exists());
    assert!(!active_dir.exists());
}

#[test]
fn sweep_deduplicates_roots_and_non_prunable_wins() {
    let root = scratch("dsh-spill-test-");
    let dir = session(root.path(), "sess-1");
    write_aged(&dir.join("old.txt"), "x", 40.0);
    let candidate = |prune| SweepRoot {
        path: root.path().to_path_buf(),
        prune_when_empty: prune,
    };
    sweep_spill_roots(&[candidate(true), candidate(false), candidate(true)], cutoff_days(30.0), &|_| {});
    assert!(!dir.exists());
    assert!(root.path().exists());
}

#[tokio::test]
async fn sweep_keeps_a_discovered_root_that_holds_a_fresh_file() {
    let root = scratch("dsh-spill-test-");
    let prior = tempfile::Builder::new().prefix("dsh-spill-").rand_bytes(6).tempdir_in(CHECKS).unwrap();
    let dir = session(prior.path(), "sess");
    write_aged(&dir.join("fresh.txt"), "y", 1.0);
    run_sweep(
        root.path(),
        vec![SweepRoot {
            path: prior.path().to_path_buf(),
            prune_when_empty: true,
        }],
        30.0,
    )
    .await;
    assert!(prior.path().exists());
    assert!(dir.exists());
}

#[tokio::test]
async fn sweep_covers_the_configured_root_and_discovered_default_roots() {
    let root = scratch("dsh-spill-test-");
    let fake_tmp = scratch("dsh-faketmp-");
    let prior = tempfile::Builder::new().prefix("dsh-spill-").rand_bytes(6).tempdir_in(fake_tmp.path()).unwrap().keep();
    let prior_old = session(&prior, "old-sess").join("old.txt");
    write_aged(&prior_old, "x", 40.0);
    let cfg_old = session(root.path(), "sess-1").join("old.txt");
    write_aged(&cfg_old, "x", 40.0);
    let ctx = root_ctx(Path::new(CHECKS));
    let seams = SweepSeams {
        defaults_base: Some(s(fake_tmp.path())),
        gather: None,
    };
    let (fiber, _) = mount_local(&ctx, json!({"root": s(root.path()), "cleanupPeriodDays": 30}), seams);
    fiber.stop(&ctx);
    ctx.root().settle().await;
    assert!(!prior_old.exists());
    assert!(!cfg_old.exists());
    assert!(!prior.exists());
    assert!(root.path().exists());
}

#[tokio::test]
async fn sweep_deduplicates_an_active_root_that_is_also_discovered() {
    let fake_tmp = scratch("dsh-faketmp-");
    let active_default = tempfile::Builder::new().prefix("dsh-spill-").rand_bytes(6).tempdir_in(fake_tmp.path()).unwrap().keep();
    let old = session(&active_default, "sess-1").join("old.txt");
    write_aged(&old, "x", 40.0);
    let ctx = root_ctx(Path::new(CHECKS));
    let seams = SweepSeams {
        defaults_base: Some(s(fake_tmp.path())),
        gather: None,
    };
    let (fiber, _) = mount_local(&ctx, json!({"root": s(&active_default), "cleanupPeriodDays": 30}), seams);
    fiber.stop(&ctx);
    ctx.root().settle().await;
    assert!(!old.exists());
    assert!(active_default.exists());
}

#[cfg(unix)]
#[test]
fn gather_deduplicates_a_configured_symlink_alias_by_identity() {
    let root = scratch("dsh-spill-test-");
    let fake_tmp = scratch("dsh-faketmp-");
    let active_default = tempfile::Builder::new().prefix("dsh-spill-").rand_bytes(6).tempdir_in(fake_tmp.path()).unwrap().keep();
    let alias = root.path().join("configured-root");
    std::os::unix::fs::symlink(&active_default, &alias).unwrap();
    let old = session(&active_default, "sess-1").join("old.txt");
    write_aged(&old, "x", 40.0);
    let roots = gather_sweep_roots(&alias, &|_| {}, fake_tmp.path());
    assert_eq!(
        roots,
        vec![SweepRoot {
            path: std::fs::canonicalize(&active_default).unwrap(),
            prune_when_empty: false
        }]
    );
    sweep_spill_roots(&roots, cutoff_days(30.0), &|_| {});
    assert!(!old.exists());
    assert!(active_default.exists());
    let saved = local::save_text_file(&s(&alias), "next", "ok.txt", "ok").unwrap();
    assert_eq!(std::fs::read_to_string(saved.path).unwrap(), "ok");
}

#[test]
fn gather_omits_a_missing_active_root() {
    let root = scratch("dsh-spill-test-");
    assert_eq!(gather_sweep_roots(&root.path().join("missing"), &|_| {}, root.path()), vec![]);
}

#[cfg(unix)]
#[test]
fn gather_skips_a_root_another_user_could_replace() {
    use std::os::unix::fs::PermissionsExt;
    let root = scratch("dsh-spill-test-");
    let unsafe_parent = root.path().join("unsafe-parent");
    let unsafe_root = unsafe_parent.join("configured");
    std::fs::create_dir_all(&unsafe_root).unwrap();
    let old = session(&unsafe_root, "sess-1").join("old.txt");
    write_aged(&old, "x", 40.0);
    std::fs::set_permissions(&unsafe_parent, std::fs::Permissions::from_mode(0o777)).unwrap();
    let (seen, warn) = warnings();
    let roots = gather_sweep_roots(&unsafe_root, &warn, &root.path().join("missing-discovery-base"));
    assert_eq!(roots, vec![]);
    assert!(old.exists());
    assert!(seen.lock().unwrap().iter().any(|m| m.contains("skipped unsafe root")));
    std::fs::set_permissions(&unsafe_parent, std::fs::Permissions::from_mode(0o755)).unwrap();
}

#[tokio::test]
async fn sweep_does_not_block_activation_but_disposal_awaits_it() {
    let root = scratch("dsh-spill-test-");
    let old = session(root.path(), "sess-1").join("old.txt");
    write_aged(&old, "x", 40.0);
    let (release, barrier) = std::sync::mpsc::channel::<()>();
    let barrier = Mutex::new(barrier);
    let root_path = root.path().to_path_buf();
    let seams = SweepSeams {
        defaults_base: None,
        gather: Some(Arc::new(move |_: &Path, _: &(dyn Fn(&str) + Sync)| {
            let _ = barrier.lock().unwrap().recv();
            vec![active(&root_path)]
        })),
    };
    let ctx = root_ctx(Path::new(CHECKS));
    let (fiber, _) = mount_local(&ctx, json!({"root": s(root.path()), "cleanupPeriodDays": 30}), seams);
    assert_eq!(fiber.state(), FiberState::Active);
    assert!(old.exists());
    let saved = spill_store(&ctx).unwrap().save_text(request("the full body")).await.unwrap();
    assert_eq!(std::fs::read_to_string(saved.locator).unwrap(), "the full body");
    release.send(()).unwrap();
    fiber.stop(&ctx);
    ctx.root().settle().await;
    assert!(!old.exists());
}

#[test]
fn sweep_contains_an_unsafe_root_and_a_failing_sink() {
    let root = scratch("dsh-spill-test-");
    let file = root.path().join("not-a-dir");
    std::fs::write(&file, "x").unwrap();
    let (seen, warn) = warnings();
    sweep_spill_roots(&[active(&file)], crate::plugins::now_ms() as f64, &warn);
    assert!(seen.lock().unwrap().iter().any(|m| m.contains("skipped unsafe root")));
    let calls = Mutex::new(0);
    let failing = |_: &str| {
        *calls.lock().unwrap() += 1;
        panic!("logger failed");
    };
    let hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    sweep_spill_roots(&[active(&file)], crate::plugins::now_ms() as f64, &failing);
    std::panic::set_hook(hook);
    assert_eq!(*calls.lock().unwrap(), 1);
}

#[test]
fn sweep_is_silent_for_a_missing_root() {
    let root = scratch("dsh-spill-test-");
    let (seen, warn) = warnings();
    sweep_spill_roots(&[active(&root.path().join("never-created"))], crate::plugins::now_ms() as f64, &warn);
    assert!(seen.lock().unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn discovery_returns_only_real_default_shaped_directories() {
    let base = scratch("dsh-disc-");
    let real = tempfile::Builder::new().prefix("dsh-spill-").rand_bytes(6).tempdir_in(base.path()).unwrap().keep();
    std::fs::create_dir(base.path().join("unrelated-dir")).unwrap();
    std::fs::write(base.path().join("dsh-spill-file01"), "x").unwrap();
    std::os::unix::fs::symlink(&real, base.path().join("dsh-spill-link01")).unwrap();
    assert_eq!(
        discover_default_roots(&|_| {}, base.path()),
        vec![std::fs::canonicalize(&real).unwrap()]
    );
}

#[test]
fn discovery_warns_when_the_base_is_unreadable() {
    let root = scratch("dsh-spill-test-");
    let (seen, warn) = warnings();
    assert!(discover_default_roots(&warn, &root.path().join("no-such-base")).is_empty());
    assert!(seen.lock().unwrap().iter().any(|m| m.contains("failed to scan")));
}

/// loader-composition.spec.ts: a mounted row applies its configuration and
/// its fiber-owned sweep completes on disposal.
#[tokio::test]
async fn loader_composition_prunes_only_expired_session_contents() {
    let root = scratch("dsh-spill-loader-");
    let old_dir = session(root.path(), "old-session");
    let fresh_dir = session(root.path(), "fresh-session");
    let old = old_dir.join("old.txt");
    let fresh = fresh_dir.join("fresh.txt");
    write_aged(&old, "old", 40.0);
    write_aged(&fresh, "fresh", 1.0);
    let ctx = root_ctx(Path::new(CHECKS));
    let fiber = ctx
        .plugin(
            super::plugin("@deepseek-ai/dsh-spill-local").unwrap(),
            json!({"root": s(root.path()), "cleanupPeriodDays": 30}),
            Scope::default(),
        )
        .unwrap();
    assert_eq!(fiber.state(), FiberState::Active);
    ctx.dispose_all().await;
    assert!(!old.exists() && !old_dir.exists());
    assert!(fresh.exists() && fresh_dir.exists());
    assert!(root.path().exists());
}

// --- spill-policy: retention.spec.ts ---

fn text(value: &str) -> Value {
    json!({"type": "text", "text": value})
}

fn image(name: &str) -> Value {
    json!({"type": "image", "attachment": {"attachmentId": format!("sha256:{}", name.repeat(64)), "mediaType": "image/png", "width": 1, "height": 1, "bytes": 1}})
}

fn length_price(block: &Value) -> u64 {
    if block["type"] == "text" {
        block["text"].as_str().unwrap().encode_utf16().count() as u64
    } else {
        2
    }
}

#[test]
fn retention_keeps_images_in_place_around_a_truncated_middle() {
    let (first, last) = (image("a"), image("b"));
    let result = retain_content(
        &[text("AA"), first.clone(), text("B1B2B3B4B5"), last.clone(), text("CC")],
        12,
        &length_price,
    );
    assert_eq!(result.head, vec![text("AA"), first, text("B1")]);
    assert_eq!(result.tail, vec![text("B5"), last, text("CC")]);
    assert_eq!((result.omitted_bytes, result.omitted_images), (6, 0));
}

#[test]
fn retention_omits_a_middle_image_with_its_text() {
    let result = retain_content(&[text(&"A".repeat(20)), image("a"), text(&"C".repeat(20))], 10, &length_price);
    assert_eq!(result.head, vec![text("AAAAA")]);
    assert_eq!(result.tail, vec![text("CCCCC")]);
    assert_eq!((result.omitted_bytes, result.omitted_images), (30, 1));
}

#[test]
fn retention_does_not_cross_an_unfitting_image() {
    let price = |block: &Value| if block["type"] == "image" { 5 } else { length_price(block) };
    let result = retain_content(&[text("A"), image("a"), text("B")], 6, &price);
    assert_eq!(result.head, vec![text("A")]);
    assert_eq!(result.tail, vec![text("B")]);
    assert_eq!((result.omitted_bytes, result.omitted_images), (0, 1));
}

#[test]
fn retention_never_duplicates_overlapping_ends() {
    let result = retain_content(&[text("AB"), image("a"), text("CD")], 100, &length_price);
    let mut all = result.head.clone();
    all.extend(result.tail.clone());
    assert_eq!(all, vec![text("AB"), image("a"), text("CD")]);
    assert_eq!((result.omitted_bytes, result.omitted_images), (0, 0));
}

#[test]
fn retention_omits_everything_when_the_budget_is_spent() {
    let result = retain_content(&[text("雪"), image("a")], 0, &length_price);
    assert!(result.head.is_empty() && result.tail.is_empty());
    assert_eq!((result.omitted_bytes, result.omitted_images), (3, 1));
}

#[test]
fn retention_omits_a_suffix_whose_framing_exceeds_the_budget() {
    let price = |block: &Value| if block["type"] == "text" { length_price(block) + 4 } else { 2 };
    let result = retain_content(&[text("ABC")], 4, &price);
    assert!(result.head.is_empty() && result.tail.is_empty());
    assert_eq!((result.omitted_bytes, result.omitted_images), (3, 0));
}

#[test]
fn retention_drops_an_incomplete_surrogate_pair_at_the_prefix() {
    let result = retain_content(&[text("A😀middleZ")], 4, &length_price);
    assert_eq!(result.head, vec![text("A")]);
    assert_eq!(result.tail, vec![text("eZ")]);
    assert_eq!(result.omitted_bytes, "😀middl".len() as u64);
}

#[test]
fn retention_does_not_split_a_pair_at_either_end() {
    let result = retain_content(&[text("A😀middle😀Z")], 5, &length_price);
    assert_eq!(result.head, vec![text("A😀")]);
    assert_eq!(result.tail, vec![text("Z")]);
    assert_eq!(result.omitted_bytes, "middle😀".len() as u64);
}

// --- spill-policy: spill-policy.spec.ts (recorded outcomes) ---

struct Owner(String);
impl AgentHandle for Owner {
    fn id(&self) -> String {
        self.0.clone()
    }
    fn header(&self) -> Value {
        json!({"id": self.0})
    }
    fn cwd(&self) -> String {
        String::new()
    }
    fn context(&self) -> Context {
        unreachable!("the policy reads no agent context")
    }
    fn append(&self, _: &str, _: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        unreachable!()
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, _: Value) -> Result<(), String> {
        Ok(())
    }
    fn event_at(&self, _: u64) -> Option<Arc<Value>> {
        None
    }
    fn snapshot_events(&self, _: u64, _: Option<u64>) -> Vec<Arc<Value>> {
        Vec::new()
    }
    fn status(&self) -> AgentStatusKind {
        AgentStatusKind::Idle
    }
}

/// The stub store of the recording (`/spill/<name>`, its retrieval hint).
struct RecordingStore {
    saves: Mutex<Vec<SaveTextSpill>>,
    fail: bool,
}

impl SpillStore for RecordingStore {
    fn save_text(&self, input: SaveTextSpill) -> BoxFuture<'static, Result<SpillRef, String>> {
        if self.fail {
            return Box::pin(async { Err("Error: disk full".to_owned()) });
        }
        self.saves.lock().unwrap().push(input.clone());
        Box::pin(async move {
            Ok(SpillRef {
                locator: format!("/spill/{}", input.suggested_name),
                bytes: input.content.len() as u64,
                retrieval_hint: "Use the stub retrieval path.".into(),
            })
        })
    }
}

fn decision_from_json(value: &Value) -> PostToolDecision {
    let contexts = value["additionalContexts"].as_array().cloned().unwrap_or_default();
    match value["kind"].as_str() {
        Some("block") => PostToolDecision::Block {
            feedback: value["feedback"].as_array().cloned().unwrap_or_default(),
            info: value.get("info").cloned(),
            additional_contexts: contexts,
        },
        _ => PostToolDecision::Accept {
            content: value["content"].as_array().cloned(),
            value: value.get("value").cloned(),
            additional_contexts: contexts,
        },
    }
}

fn decision_to_json(decision: &PostToolDecision) -> Value {
    match decision {
        PostToolDecision::Accept {
            content,
            value,
            additional_contexts,
        } => {
            let mut out = json!({"kind": "accept"});
            if let Some(content) = content {
                out["content"] = Value::Array(content.clone());
            }
            if let Some(value) = value {
                out["value"] = value.clone();
            }
            if !additional_contexts.is_empty() {
                out["additionalContexts"] = Value::Array(additional_contexts.clone());
            }
            out
        }
        PostToolDecision::Block {
            feedback,
            info,
            additional_contexts,
        } => {
            let mut out = json!({"kind": "block", "feedback": feedback});
            if let Some(info) = info {
                out["info"] = info.clone();
            }
            if !additional_contexts.is_empty() {
                out["additionalContexts"] = Value::Array(additional_contexts.clone());
            }
            out
        }
    }
}

#[tokio::test]
async fn policy_matches_the_recorded_original_outcomes() {
    let recorded: Value =
        serde_json::from_str(include_str!("testdata/policy-expected.json")).unwrap();
    for (case, expected) in recorded.as_object().unwrap() {
        let input = &expected["input"];
        let opts = &input["opts"];
        let store = Arc::new(RecordingStore {
            saves: Mutex::default(),
            fail: opts["fail"] == true,
        });
        let warns = Arc::new(Mutex::new(Vec::<String>::new()));
        let sink = warns.clone();
        let lookup: SpillStoreService = store.clone();
        let no_store = opts["noStore"] == true;
        let env = PolicyEnv {
            max_tokens: input["cap"].as_u64().unwrap(),
            spill_store: Arc::new(move || (!no_store).then(|| lookup.clone())),
            warn: Arc::new(move |message| sink.lock().unwrap().push(message.to_owned())),
        };
        let exec = ToolExecution {
            agent: (opts["noOwner"] != true).then(|| Arc::new(Owner("s1".into())) as _),
            parent: opts["parent"].as_str().map(str::to_owned),
            name: opts["name"].as_str().unwrap_or("big").to_owned(),
            call_id: "call-big".into(),
            arguments: json!({}),
            signal: never(),
        };
        let result = ToolOutcome {
            content: input["content"].as_array().unwrap().clone(),
            is_error: false,
            meta: None,
            ..ToolOutcome::default()
        };
        let downstream = opts
            .get("decision")
            .map(decision_from_json)
            .unwrap_or_else(PostToolDecision::accept);
        let decision = policy::post_execute(&env, &exec, &result, downstream).await;
        assert_eq!(decision_to_json(&decision), expected["decision"], "{case}: decision");
        let saves: Vec<Value> = store
            .saves
            .lock()
            .unwrap()
            .iter()
            .map(|save| {
                json!({"owner": {"sessionId": save.owner.session_id}, "source": save.source.to_json(), "suggestedName": save.suggested_name, "content": save.content})
            })
            .collect();
        assert_eq!(Value::Array(saves), expected["saves"], "{case}: saves");
        assert_eq!(json!(*warns.lock().unwrap()), expected["warns"], "{case}: warnings");
    }
}

#[test]
fn policy_rejects_a_negative_or_fractional_cap() {
    assert_eq!(
        policy::parse_config(&json!({"maxInlineTokens": -1})).unwrap_err(),
        "spill-policy: maxInlineTokens must be a non-negative integer (got -1)"
    );
    assert_eq!(
        policy::parse_config(&json!({"maxInlineTokens": 1.5})).unwrap_err(),
        "spill-policy: maxInlineTokens must be a non-negative integer (got 1.5)"
    );
    assert_eq!(
        policy::parse_config(&json!({"maxInlineTokens": "x"})).unwrap_err(),
        "$.maxInlineTokens expected number but got x"
    );
    assert_eq!(policy::parse_config(&json!({})).unwrap(), None);
    assert_eq!(policy::parse_config(&json!({"maxInlineTokens": 12500})).unwrap(), Some(12500));
}

#[tokio::test]
async fn policy_bounds_within_the_cap_and_images_keep_their_content() {
    // The replacement stays within the cap (spill-policy.spec.ts "spills the
    // full text"); an image result has no image token calculator in the port.
    let store: SpillStoreService = Arc::new(RecordingStore {
        saves: Mutex::default(),
        fail: false,
    });
    let warns = Arc::new(Mutex::new(Vec::<String>::new()));
    let sink = warns.clone();
    let env = PolicyEnv {
        max_tokens: 64,
        spill_store: Arc::new(move || Some(store.clone())),
        warn: Arc::new(move |message| sink.lock().unwrap().push(message.to_owned())),
    };
    let exec = ToolExecution {
        agent: Some(Arc::new(Owner("s1".into()))),
        parent: None,
        name: "big".into(),
        call_id: "c".into(),
        arguments: json!({}),
        signal: never(),
    };
    let body = format!("{}{}", "HEAD".repeat(200), "TAIL".repeat(200));
    let bounded = policy::bound(&env, &exec, &[text(&body)], "big", "c", "result").await.unwrap();
    assert!(crate::plugins::agentflow::token_meter::estimate_content(&bounded) <= 64);
    let with_image = [text(&"x".repeat(1000)), image("a")];
    assert!(policy::bound(&env, &exec, &with_image, "big", "c", "result").await.is_none());
    assert_eq!(
        warns.lock().unwrap().last().unwrap(),
        "spill-policy: Error: the current model has no image token calculator; keeping the inline content"
    );
}
