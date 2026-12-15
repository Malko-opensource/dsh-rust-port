//! End-to-end cases on a real plugin host with real agents and Session logs:
//! the recorded snapshot scenarios (snapshots/session/fs-*, apply-patch-*)
//! and cases from packages/fs/*/tests. Expected texts are the recorded
//! results with `{{cwd}}` replaced by the agent's directory, or values
//! recorded by running the original modules under Node (noted per case).
use super::search::set_rg_path;
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::tools::Tools;
use crate::plugin_host::registries::working_directory::{WorkingDirectoryRead, WorkingDirectoryService};
use crate::plugin_host::registries::{AgentHandle, AgentRef, Signal};
use crate::plugin_host::{Context, FiberState, Plugin, Root, RootFacts};
use crate::plugins::agent_loop::{Agent, Agents};
#[cfg(unix)]
use chrono::TimeZone;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::watch;

use super::test_scratch as scratch;

/// The ripgrep the search cases run: `DSH_TEST_RG` when set, else the
/// packaged resolution. `None` skips those cases (reported on stderr).
fn test_rg() -> Option<PathBuf> {
    let chosen = std::env::var_os("DSH_TEST_RG").map(PathBuf::from).or_else(|| {
        set_rg_path(None);
        super::search::resolve_rg_path()
    });
    if chosen.is_none() {
        eprintln!("skipped: no packaged ripgrep (set DSH_TEST_RG)");
    }
    set_rg_path(chosen.clone());
    chosen
}

const PLATFORM: &str = if cfg!(windows) {
    "win32"
} else if cfg!(target_os = "macos") {
    "darwin"
} else {
    "linux"
};

struct Harness {
    ctx: Context,
    dir: tempfile::TempDir,
}

fn package(name: &str) -> Arc<dyn Plugin> {
    super::plugin(name)
        .or_else(|| crate::plugins::core::plugin(name))
        .or_else(|| crate::plugins::agent_loop::plugin(name))
        .or_else(|| crate::plugins::session_persistence_jsonl::plugin(name))
        .or_else(|| crate::plugins::permissions::plugin(name))
        .or_else(|| crate::plugins::shell::plugin(name))
        .or_else(|| crate::plugins::attachments::plugin(name))
        .or_else(|| crate::plugins::interim::plugin(name))
        .unwrap_or_else(|| panic!("no plugin {name}"))
}

fn host(packages: &[(&str, Value)]) -> Harness {
    host_with(packages, None)
}

/// [`host`], with `workingDirectory` served by `directory` instead of the
/// interim provider when given.
fn host_with(packages: &[(&str, Value)], directory: Option<WorkingDirectoryService>) -> Harness {
    let dir = tempfile::Builder::new().prefix("fs-test-").tempdir_in(scratch()).unwrap();
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: dir.path().to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: PLATFORM,
        resolve_package: Box::new(|_| None),
    });
    let h = Harness { ctx, dir };
    let root = h.dir.path().join("sessions").to_string_lossy().into_owned();
    h.mount("@deepseek-ai/dsh-session-persistence-jsonl", json!({"root": root, "compression": "none"}));
    h.mount("@deepseek-ai/dsh-subprocess-local", json!({}));
    for name in ["@deepseek-ai/dsh-llm", "@deepseek-ai/dsh-agent", "@deepseek-ai/dsh-agent-loop", "@deepseek-ai/dsh-system-prompt", "@deepseek-ai/dsh-tools"] {
        h.mount(name, json!({}));
    }
    match directory {
        None => h.mount("@deepseek-ai/dsh-working-directory", json!({})),
        Some(service) => {
            crate::plugin_host::registries::working_directory::provide(&h.ctx, service, None).unwrap();
        }
    }
    for (name, config) in packages {
        h.mount(name, config.clone());
    }
    h
}

/// The default composition of these cases: fs-local, the observation policy
/// and every fs tool.
fn standard() -> Harness {
    host(&[
        ("@deepseek-ai/dsh-fs-local", json!({})),
        ("@deepseek-ai/dsh-fs-observation-policy", json!({})),
        ("@deepseek-ai/dsh-tool-fs", json!({})),
        ("@deepseek-ai/dsh-tool-fs-search", json!({"sampleOverCapGlobResults": false})),
        ("@deepseek-ai/dsh-tool-str-replace-editor", json!({})),
    ])
}

impl Harness {
    fn mount(&self, name: &str, config: Value) {
        let fiber = self.ctx.plugin(package(name), config, Scope::default()).expect("plugin");
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    }

    fn workspace(&self) -> PathBuf {
        let path = self.dir.path().join("ws");
        std::fs::create_dir_all(&path).unwrap();
        dunce::canonicalize(path).unwrap()
    }

    fn cwd(&self) -> String {
        self.workspace().to_string_lossy().into_owned()
    }

    fn write(&self, relative: &str, content: &str) {
        let path = self.workspace().join(relative);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    fn read(&self, relative: &str) -> String {
        std::fs::read_to_string(self.workspace().join(relative)).unwrap()
    }

    async fn agent(&self, id: &str) -> AgentRef {
        let agents = self.ctx.get::<Agents>("agents").unwrap();
        let agent: Arc<Agent> = agents.create(id, &self.cwd(), "mock", "mock").await.unwrap();
        let agent: AgentRef = agent;
        agent.append("turn/start", json!({"turn": 1}), None, false).unwrap();
        agent
    }

    /// Run one call through the tools registry; returns the recorded
    /// `tool/result` data (`message.content[0].text`, `isError`, `meta`).
    async fn call(&self, agent: &AgentRef, name: &str, args: Value) -> Called {
        let tools = self.ctx.get::<Tools>("tools").unwrap();
        let (_tx, signal) = watch::channel(false);
        let id = format!("call-{}", uuid::Uuid::new_v4());
        let arguments = Value::String(args.to_string());
        tools
            .execute(agent, 1, 1, &[json!({"id": id, "name": name, "arguments": arguments})], &signal)
            .await
            .unwrap();
        let agents = self.ctx.get::<Agents>("agents").unwrap();
        let live = agents.get(&agent.id()).unwrap();
        let events = live.session().logical_events().unwrap();
        let result = events
            .iter()
            .rev()
            .map(|text| serde_json::from_str::<Value>(text).unwrap())
            .find(|event| event["type"] == "tool/result")
            .unwrap();
        let data = &result["data"];
        Called {
            text: data["message"]["content"][0]["text"].as_str().unwrap_or_default().replace(&self.cwd(), "{{cwd}}"),
            is_error: data["message"]["isError"].as_bool().unwrap(),
            meta: serde_json::from_str(&data.get("meta").cloned().unwrap_or(Value::Null).to_string().replace(&self.cwd(), "{{cwd}}")).unwrap(),
            data: data.clone(),
        }
    }

    fn tool_names(&self) -> Vec<String> {
        self.ctx.get::<Tools>("tools").unwrap().definitions().into_iter().map(|d| d.name).collect()
    }
}

#[derive(Debug)]
struct Called {
    text: String,
    is_error: bool,
    meta: Value,
    /// The persisted `tool/result` data.
    data: Value,
}

// ----------------------------------------------------- snapshot scenarios

#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn fs_read_matches_the_recorded_scenario() {
    let h = standard();
    h.write("greeting.txt", "hello\n");
    let agent = h.agent("s-read").await;
    let out = h.call(&agent, "read", json!({"file_path": "greeting.txt"})).await;
    assert_eq!(out.text, "<path>{{cwd}}/greeting.txt</path>\n<type>file</type>\n<content>\n1: hello\n\n(End of file - total 1 lines)\n</content>");
    assert!(!out.is_error);
    assert_eq!(out.meta, json!({"path": "{{cwd}}/greeting.txt", "offset": 1, "lines": [{"number": 1, "text": "hello"}], "totalLines": 1}));
}

#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn fs_read_window_matches_the_recorded_scenario() {
    let h = standard();
    let words = ["one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    h.write("big.txt", &words.iter().map(|w| format!("line {w}\n")).collect::<String>());
    let agent = h.agent("s-window").await;
    let out = h.call(&agent, "read", json!({"file_path": "big.txt", "offset": 5, "limit": 4})).await;
    assert_eq!(out.text, "<path>{{cwd}}/big.txt</path>\n<type>file</type>\n<content>\n5: line five\n6: line six\n7: line seven\n8: line eight\n\n(Showing lines 5-8 of 10. Use offset=9 to continue.)\n</content>");
    assert_eq!(out.meta["totalLines"], json!(10));
}

#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn fs_write_overwrite_and_edit_match_the_recorded_scenarios() {
    let h = standard();
    h.write("data.txt", "original contents");
    h.write("config.txt", "mode=DEBUG\nlevel=info");
    let agent = h.agent("s-write").await;
    h.call(&agent, "read", json!({"file_path": "data.txt"})).await;
    let out = h.call(&agent, "write", json!({"file_path": "data.txt", "content": "replaced"})).await;
    assert_eq!(out.text, "<path>{{cwd}}/data.txt</path>\n<type>file</type>\n<content>\nUpdated file\n</content>");
    assert_eq!(out.meta, json!({"operation": "update", "path": "{{cwd}}/data.txt", "diffs": [{"path": "{{cwd}}/data.txt", "oldText": "original contents", "newText": "replaced"}]}));
    assert_eq!(h.read("data.txt"), "replaced");

    h.call(&agent, "read", json!({"file_path": "config.txt"})).await;
    let out = h.call(&agent, "edit", json!({"file_path": "config.txt", "old_string": "DEBUG", "new_string": "RELEASE"})).await;
    assert_eq!(out.text, "The file {{cwd}}/config.txt has been updated successfully.");
    assert_eq!(out.meta, json!({"path": "{{cwd}}/config.txt", "diffs": [{"path": "{{cwd}}/config.txt", "oldText": "mode=DEBUG\nlevel=info", "newText": "mode=RELEASE\nlevel=info"}]}));
    assert_eq!(h.read("config.txt"), "mode=RELEASE\nlevel=info");
}

#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn fs_write_creates_a_new_file() {
    let h = standard();
    let agent = h.agent("s-create").await;
    let out = h.call(&agent, "write", json!({"file_path": "new/notes.md", "content": "hi"})).await;
    assert_eq!(out.text, "<path>{{cwd}}/new/notes.md</path>\n<type>file</type>\n<content>\nCreated file\n</content>");
    assert_eq!(out.meta, json!({"operation": "create", "path": "{{cwd}}/new/notes.md", "diffs": []}));
}

#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn fs_policy_reject_matches_the_recorded_scenario() {
    let h = standard();
    h.write("settings.txt", "x=1");
    let agent = h.agent("s-policy").await;
    let out = h.call(&agent, "write", json!({"file_path": "settings.txt", "content": "x=2"})).await;
    assert!(out.is_error);
    assert_eq!(out.text, "Error: cannot modify \"{{cwd}}/settings.txt\": file has not been read — read the file, then retry");
    assert_eq!(h.read("settings.txt"), "x=1");
}

#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn apply_patch_update_matches_the_recorded_scenario() {
    let h = standard();
    h.write("src/a.ts", "export const alpha = 1;\n");
    h.write("src/b.ts", "export const beta = 2;\n");
    let agent = h.agent("s-patch").await;
    let read = h.call(&agent, "read", json!({"file_path": "src/a.ts"})).await;
    assert_eq!(read.meta["lang"], json!("ts"));
    h.call(&agent, "read", json!({"file_path": "src/b.ts"})).await;
    let patch = "*** Begin Patch\n*** Update File: src/a.ts\n@@\n-export const alpha = 1;\n+export const ALPHA = 1;\n*** Update File: src/b.ts\n@@\n-export const beta = 2;\n+export const BETA = 2;\n*** Add File: src/c.ts\n+export const c = 3;\n*** End Patch";
    let out = h.call(&agent, "apply_patch", json!({"input": patch})).await;
    assert_eq!(out.text, "Success. Updated the following files:\nA {{cwd}}/src/c.ts\nM {{cwd}}/src/a.ts\nM {{cwd}}/src/b.ts");
    assert_eq!(out.meta, json!({"diffs": [{"path": "{{cwd}}/src/a.ts", "oldText": "export const alpha = 1;", "newText": "export const ALPHA = 1;"}, {"path": "{{cwd}}/src/b.ts", "oldText": "export const beta = 2;", "newText": "export const BETA = 2;"}], "stopped": false}));
    assert_eq!(h.read("src/a.ts"), "export const ALPHA = 1;\n");
    assert_eq!(h.read("src/c.ts"), "export const c = 3;\n");
}

#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn apply_patch_rejected_matches_the_recorded_scenario() {
    let h = standard();
    h.write("src/unread.txt", "a\n");
    let agent = h.agent("s-reject").await;
    let patch = "*** Begin Patch\n*** Update File: src/unread.txt\n@@\n-a\n+b\n*** End Patch";
    let out = h.call(&agent, "apply_patch", json!({"input": patch})).await;
    assert!(out.is_error);
    assert_eq!(out.text, "Error: Patch rejected before any change (1 problems):\n- operation 1 (update {{cwd}}/src/unread.txt, patch line 2): cannot modify \"{{cwd}}/src/unread.txt\": file has not been read — read the file, then retry");
}

#[cfg(unix)]
#[tokio::test]
async fn apply_patch_partial_matches_the_recorded_scenario() {
    use std::os::unix::fs::PermissionsExt;
    let h = standard();
    let locked = h.workspace().join("locked");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o555)).unwrap();
    let agent = h.agent("s-partial").await;
    let patch = "*** Begin Patch\n*** Add File: first.txt\n+published\n*** Add File: locked/second.txt\n+blocked\n*** End Patch";
    let out = h.call(&agent, "apply_patch", json!({"input": patch})).await;
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(out.text, "Patch stopped after 1 of 2 operations.\nCompleted:\nA {{cwd}}/first.txt\nFailed:\n- operation 2 (add {{cwd}}/locked/second.txt, patch line 4): cannot write \"{{cwd}}/locked/second.txt\": permission denied");
    assert_eq!(out.meta, json!({"diffs": [], "stopped": true}));
}

/// snapshots/session/fs-glob-sampling (workspace setup `fixed-search-mtimes`).
/// The recording ran with a spill store; with none composed yet, the recovery
/// sentence is the original's unsaved-result wording.
#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn fs_glob_sampling_matches_the_recorded_scenario() {
    if test_rg().is_none() {
        return;
    }
    let h = host(&[
        ("@deepseek-ai/dsh-tool-fs-search", json!({"sampleOverCapGlobResults": true, "globMaxResults": 4})),
    ]);
    let files = ["archive/a.ts", "archive/b.ts", "archive/c.ts", "docs/guide.md", "src/index.ts", "test/spec.ts", "top.txt", "notes.md"];
    // The fixture sets `new Date(2000, 0, 1, 0, 0, 0, index + 1)` (index+1 ms);
    // the check volume (HFS+) keeps whole seconds, so the same ascending order
    // is set one second apart.
    let offset = chrono::Local
        .with_ymd_and_hms(2000, 1, 1, 0, 0, 0)
        .single()
        .unwrap()
        .timestamp_millis();
    for (index, relative) in files.iter().enumerate() {
        let path = format!("tree/{relative}");
        h.write(&path, "fixture\n");
        let when = std::time::UNIX_EPOCH + std::time::Duration::from_millis((offset + (index as i64 + 1) * 1000) as u64);
        std::fs::File::options().write(true).open(h.workspace().join(&path)).unwrap().set_modified(when).unwrap();
    }
    let agent = h.agent("s-glob").await;
    let sample = "tree/archive/a.ts\ntree/docs/guide.md\ntree/src/index.ts\ntree/test/spec.ts\n\n(Showing 4 of 8 paths, sampled across 4 of the 6 top-level entries this pattern matched instead of taken in modification-time order. Narrow path to inspect a specific subtree.";
    let meta = json!({"shape": "paths", "paths": ["tree/archive/a.ts", "tree/docs/guide.md", "tree/src/index.ts", "tree/test/spec.ts"], "truncated": true, "total": 8});
    // No spill store: the original's unsaved-result wording.
    let out = h.call(&agent, "glob", json!({"pattern": "*", "path": "tree"})).await;
    assert!(!out.is_error, "{}", out.text);
    assert_eq!(out.text, format!("{sample} The complete result could not be saved; narrow pattern or path to see more.)"));
    assert_eq!(out.meta, meta);
    // With a store (as recorded): the complete sorted list is saved and named.
    let store = Arc::new(StubSpill::default());
    crate::plugins::spill::provide(&h.ctx, store.clone()).unwrap();
    let out = h.call(&agent, "glob", json!({"pattern": "*", "path": "tree"})).await;
    assert_eq!(out.text, format!("{sample} Full sorted result stored at: /spill/glob-results.txt. Use read with offset/limit, or grep this path to search within it.)"));
    assert_eq!(out.meta, meta);
    let saved = store.saved.lock().unwrap().clone();
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].suggested_name, "glob-results.txt");
    assert_eq!(saved[0].owner.session_id, agent.id());
    assert!(matches!(&saved[0].source, crate::plugins::spill::SpillSource::Tool { tool_name, label, .. } if tool_name == "glob" && label == "result"));
    assert_eq!(saved[0].content, "tree/archive/a.ts\ntree/archive/b.ts\ntree/archive/c.ts\ntree/docs/guide.md\ntree/src/index.ts\ntree/test/spec.ts\ntree/top.txt\ntree/notes.md");
}

/// A `spillStore` that records each save and names it under `/spill/`;
/// `fail` makes `saveText` reject.
#[derive(Default)]
struct StubSpill {
    saved: std::sync::Mutex<Vec<crate::plugins::spill::SaveTextSpill>>,
    fail: bool,
    /// Settle the save after this long.
    delay_ms: u64,
}

impl crate::plugins::spill::SpillStore for StubSpill {
    fn save_text(&self, input: crate::plugins::spill::SaveTextSpill) -> crate::plugin_host::BoxFuture<'static, Result<crate::plugins::spill::SpillRef, String>> {
        let result = if self.fail {
            Err("Error: disk full".to_owned())
        } else {
            Ok(crate::plugins::spill::SpillRef {
                locator: format!("/spill/{}", input.suggested_name),
                bytes: input.content.len() as u64,
                retrieval_hint: "Use read with offset/limit, or grep this path to search within it.".into(),
            })
        };
        self.saved.lock().unwrap().push(input);
        let delay = std::time::Duration::from_millis(self.delay_ms);
        Box::pin(async move {
            tokio::time::sleep(delay).await;
            result
        })
    }
}

/// grep.ts `formatGrepOutput`: an over-cap result names the saved complete
/// list; a rejected save keeps the inline result with the unsaved wording.
#[tokio::test]
async fn grep_over_cap_saves_the_complete_result() {
    if test_rg().is_none() {
        return;
    }
    for fail in [false, true] {
        let h = host(&[("@deepseek-ai/dsh-tool-fs-search", json!({"sampleOverCapGlobResults": false, "grepMaxMatches": 2}))]);
        let store = Arc::new(StubSpill { fail, ..StubSpill::default() });
        crate::plugins::spill::provide(&h.ctx, store.clone()).unwrap();
        h.write("a.txt", "hit 1\nhit 2\nhit 3\n");
        let agent = h.agent("s-grep-spill").await;
        let out = h.call(&agent, "grep", json!({"pattern": "hit"})).await;
        assert!(!out.is_error, "{}", out.text);
        let recovery = if fail {
            "The complete result could not be saved; narrow pattern, path, or include to see more."
        } else {
            "Full grep result stored at: /spill/grep-results.txt. Use read with offset/limit, or grep this path to search within it."
        };
        assert_eq!(out.text, format!("Found 2 of 3 matches\n\na.txt\nLine 1: hit 1\nLine 2: hit 2\n\n({recovery})"));
        let saved = store.saved.lock().unwrap();
        assert_eq!(saved[0].suggested_name, "grep-results.txt");
        assert_eq!(saved[0].content, "Found 3 matches\n\na.txt\nLine 1: hit 1\nLine 2: hit 2\nLine 3: hit 3");
    }
}

/// The spill save runs after the call settled (the original's
/// `tools/post-execute`), outside the search deadline: a save slower than
/// `timeoutMs` still returns the saved result, not `TOOL_TIMEOUT`.
/// (The budget leaves room for rg under a loaded test machine.)
#[tokio::test]
async fn a_slow_spill_save_is_outside_the_deadline() {
    if test_rg().is_none() {
        return;
    }
    let h = host(&[("@deepseek-ai/dsh-tool-fs-search", json!({"sampleOverCapGlobResults": false, "grepMaxMatches": 1, "timeoutMs": 5000}))]);
    let store = Arc::new(StubSpill { delay_ms: 6000, ..StubSpill::default() });
    crate::plugins::spill::provide(&h.ctx, store.clone()).unwrap();
    h.write("a.txt", "hit 1\nhit 2\n");
    let agent = h.agent("s-slow-spill").await;
    let out = h.call(&agent, "grep", json!({"pattern": "hit"})).await;
    assert!(!out.is_error, "{}", out.text);
    assert!(out.text.ends_with("(Full grep result stored at: /spill/grep-results.txt. Use read with offset/limit, or grep this path to search within it.)"), "{}", out.text);
    assert_eq!(store.saved.lock().unwrap().len(), 1);
    // A failed search saves nothing.
    let failed = h.call(&agent, "grep", json!({"pattern": "("})).await;
    assert!(failed.is_error);
    assert_eq!(store.saved.lock().unwrap().len(), 1);
}

/// The persisted `tool/result` records the failure's `{name, code}`, as the
/// recorded fs-delete-recreate session does for the missing read (core/tools
/// batch.ts persists `result.error.info`). The port's
/// `ToolOutcome` has no error slot until spine ask 4 lands.
#[tokio::test]
#[ignore = "spine ask 4"]
async fn tool_results_record_the_error_identity() {
    let h = standard();
    let agent = h.agent("s-error-identity").await;
    let missing = h.call(&agent, "read", json!({"file_path": "deleted.txt"})).await;
    assert!(missing.is_error);
    assert_eq!(missing.data["error"], json!({"name": "FsError", "code": "FS_NOT_FOUND"}));
    if test_rg().is_none() {
        return;
    }
    // dsh-tool-call-timeout-policy `toolTimeoutResult`: the search is held
    // past a 1 ms budget by a subprocess that cannot finish in time.
    let h = host(&[("@deepseek-ai/dsh-tool-fs-search", json!({"sampleOverCapGlobResults": false, "timeoutMs": 1}))]);
    for index in 0..2000 {
        h.write(&format!("t/{index}.txt"), "x\n");
    }
    let agent = h.agent("s-timeout-identity").await;
    let timed = h.call(&agent, "grep", json!({"pattern": "x"})).await;
    assert_eq!(timed.text, "Error: tool call timed out after 1ms");
    assert_eq!(timed.data["error"], json!({"name": "ToolTimeoutError", "code": "TOOL_TIMEOUT"}));
}

/// snapshots/session/fs-delete-recreate (the bash `rm` step done directly).
#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn fs_delete_recreate_matches_the_recorded_scenario() {
    let h = standard();
    h.write("deleted.txt", "original\n");
    let agent = h.agent("s-delete").await;
    let before = h.call(&agent, "read", json!({"file_path": "deleted.txt"})).await;
    assert_eq!(before.text, "<path>{{cwd}}/deleted.txt</path>\n<type>file</type>\n<content>\n1: original\n\n(End of file - total 1 lines)\n</content>");
    std::fs::remove_file(h.workspace().join("deleted.txt")).unwrap();
    let missing = h.call(&agent, "read", json!({"file_path": "deleted.txt"})).await;
    assert!(missing.is_error);
    assert_eq!(missing.text, "Error: cannot read \"{{cwd}}/deleted.txt\": not found");
    let created = h.call(&agent, "write", json!({"file_path": "deleted.txt", "content": "fresh\n"})).await;
    assert!(!created.is_error, "{}", created.text);
    assert_eq!(created.text, "<path>{{cwd}}/deleted.txt</path>\n<type>file</type>\n<content>\nCreated file\n</content>");
    assert_eq!(created.meta, json!({"operation": "create", "path": "{{cwd}}/deleted.txt", "diffs": []}));
    assert_eq!(h.read("deleted.txt"), "fresh\n");
}

/// The sandboxed default composition of the escalation snapshots: the
/// session's mode `danger-full-access` and approval policy `never`.
#[cfg(unix)]
async fn sandboxed(fs_config: Value) -> (Harness, AgentRef) {
    use crate::plugins::permissions::sandbox::SandboxMode;
    use crate::plugins::permissions::sandbox_policy::set_sandbox_mode;
    use crate::plugins::permissions::user_approval::{set_approval_policy, ApprovalPolicy};
    let h = host(&[]);
    let ws = h.cwd();
    let mut fs_config = fs_config;
    fs_config["cwd"] = json!(ws);
    h.mount("@deepseek-ai/dsh-sandbox-policy", json!({"mode": "workspace-write", "workspaceRoot": ws}));
    h.mount("@deepseek-ai/dsh-user-approval", json!({}));
    h.mount("@deepseek-ai/dsh-fs-sandbox", fs_config);
    h.mount("@deepseek-ai/dsh-fs-observation-policy", json!({}));
    h.mount("@deepseek-ai/dsh-tool-fs", json!({}));
    let agent = h.agent("s-sandboxed").await;
    set_sandbox_mode(&agent, SandboxMode::DangerFullAccess).unwrap();
    set_approval_policy(&agent, ApprovalPolicy::Never).unwrap();
    (h, agent)
}

/// snapshots/session/fs-same-mode-empty-justification and fs-weaker-mode:
/// requesting the current mode (blank justification) or a weaker one needs
/// no approval, even under the `never` policy.
#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn same_and_weaker_mode_requests_match_the_recorded_scenarios() {
    for (mode, justification) in [("danger-full-access", ""), ("workspace-write", "Use fewer permissions")] {
        let (h, agent) = sandboxed(json!({})).await;
        h.write("config.txt", "mode=DEBUG\nlevel=info\n");
        let created = h
            .call(&agent, "write", json!({"file_path": "notes.txt", "content": "hello world", "sandbox_permissions": mode, "justification": justification}))
            .await;
        assert!(!created.is_error, "{mode}: {}", created.text);
        assert_eq!(created.text, "<path>{{cwd}}/notes.txt</path>\n<type>file</type>\n<content>\nCreated file\n</content>");
        assert_eq!(created.meta, json!({"operation": "create", "path": "{{cwd}}/notes.txt", "diffs": []}));
        let read = h.call(&agent, "read", json!({"file_path": "config.txt"})).await;
        assert_eq!(read.meta, json!({"path": "{{cwd}}/config.txt", "offset": 1, "lines": [{"number": 1, "text": "mode=DEBUG"}, {"number": 2, "text": "level=info"}], "totalLines": 2}));
        let edited = h
            .call(&agent, "edit", json!({"file_path": "config.txt", "old_string": "DEBUG", "new_string": "RELEASE", "sandbox_permissions": mode, "justification": justification}))
            .await;
        assert_eq!(edited.text, "The file {{cwd}}/config.txt has been updated successfully.", "{mode}");
        assert_eq!(edited.meta, json!({"path": "{{cwd}}/config.txt", "diffs": [{"path": "{{cwd}}/config.txt", "oldText": "mode=DEBUG\nlevel=info", "newText": "mode=RELEASE\nlevel=info"}]}));
        assert_eq!(h.read("config.txt"), "mode=RELEASE\nlevel=info\n");
        assert_eq!(h.read("notes.txt"), "hello world");
    }
}

/// snapshots/session/fs-write-overwrite-bounded: a replacement past the
/// configured diff basis (`diffBasisMaxBytes: 64`) reports no diff.
#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn fs_write_overwrite_bounded_matches_the_recorded_scenario() {
    let (h, agent) = sandboxed(json!({"diffBasisMaxBytes": 64})).await;
    h.write("data.txt", "original contents");
    let read = h.call(&agent, "read", json!({"file_path": "data.txt"})).await;
    assert_eq!(read.text, "<path>{{cwd}}/data.txt</path>\n<type>file</type>\n<content>\n1: original contents\n\n(End of file - total 1 lines)\n</content>");
    let content = "The replacement line is deliberately longer than the configured sixty-four byte diff-basis bound.";
    let out = h.call(&agent, "write", json!({"file_path": "data.txt", "content": content})).await;
    assert_eq!(out.text, "<path>{{cwd}}/data.txt</path>\n<type>file</type>\n<content>\nUpdated file\n</content>");
    assert_eq!(out.meta, json!({"operation": "update", "path": "{{cwd}}/data.txt", "diffs": []}));
    assert_eq!(h.read("data.txt"), content);
}

#[tokio::test]
async fn grep_groups_matches_by_file() {
    if test_rg().is_none() {
        return;
    }
    let h = host(&[("@deepseek-ai/dsh-tool-fs-search", json!({"sampleOverCapGlobResults": false}))]);
    h.write("a.txt", "alpha\nbeta\nalphabet\n");
    let agent = h.agent("s-grep").await;
    let out = h.call(&agent, "grep", json!({"pattern": "alpha"})).await;
    assert_eq!(out.text, "Found 2 matches\n\na.txt\nLine 1: alpha\nLine 3: alphabet");
    assert_eq!(out.meta, json!({"shape": "matches", "files": [{"path": "a.txt", "matches": [{"lineNumber": 1, "line": "alpha"}, {"lineNumber": 3, "line": "alphabet"}]}], "truncated": false, "total": 2}));
    let none = h.call(&agent, "grep", json!({"pattern": "zzz"})).await;
    assert_eq!(none.text, "No matches found");
    let bad = h.call(&agent, "grep", json!({"pattern": "("})).await;
    assert!(bad.is_error);
    assert!(bad.text.starts_with("Error: grep pattern rejected by ripgrep: rg: regex parse error:\n"), "{}", bad.text);
    let list = h.call(&agent, "grep", json!({"pattern": "a", "include": "*.ts,*.js"})).await;
    assert_eq!(list.text, "Error: invalid arguments: include must be one glob, not a comma-separated list (use {a,b} alternation instead)");
}

#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn str_replace_editor_view_create_replace_insert() {
    let h = standard();
    h.write("f.txt", "one\ntwo\nthree");
    let agent = h.agent("s-editor").await;
    let path = format!("{}/f.txt", h.cwd());
    let view = h.call(&agent, "str_replace_editor", json!({"command": "view", "path": path})).await;
    assert_eq!(view.text, "Here's the content of {{cwd}}/f.txt with line numbers (which has a total of 3 lines):\n     1  one\n     2  two\n     3  three\n");
    let replaced = h.call(&agent, "str_replace_editor", json!({"command": "str_replace", "path": path, "old_str": "two", "new_str": "2"})).await;
    assert_eq!(replaced.text, "The file {{cwd}}/f.txt has been edited successfully.");
    let inserted = h.call(&agent, "str_replace_editor", json!({"command": "insert", "path": path, "insert_line": 0, "new_str": "zero"})).await;
    assert_eq!(inserted.text, "The file {{cwd}}/f.txt has been edited successfully.");
    assert_eq!(h.read("f.txt"), "zero\none\n2\nthree");
    let created = h.call(&agent, "str_replace_editor", json!({"command": "create", "path": format!("{}/g.txt", h.cwd()), "file_text": "g"})).await;
    assert_eq!(created.text, "New file created successfully at: {{cwd}}/g.txt");
    let again = h.call(&agent, "str_replace_editor", json!({"command": "create", "path": format!("{}/g.txt", h.cwd()), "file_text": "g"})).await;
    assert_eq!(again.text, "Error: File already exists at: {{cwd}}/g.txt. Cannot overwrite files using command `create`.");
    let relative = h.call(&agent, "str_replace_editor", json!({"command": "view", "path": "f.txt"})).await;
    assert_eq!(relative.text, "Error: invalid arguments: The path f.txt is not an absolute path, it should start with `/`. Maybe you meant /f.txt?");
    h.write("dup.txt", "x\ny\nx");
    h.call(&agent, "str_replace_editor", json!({"command": "view", "path": format!("{}/dup.txt", h.cwd())})).await;
    let dup = h.call(&agent, "str_replace_editor", json!({"command": "str_replace", "path": format!("{}/dup.txt", h.cwd()), "old_str": "x"})).await;
    assert_eq!(dup.text, "Error: No replacement was performed. Multiple occurrences of old_str `x` in lines [1, 3]. Please ensure it is unique");
    // tools.spec.ts: multiline ambiguity and a CRLF needle matched verbatim.
    h.write("amb.txt", "alpha\nbeta\nmiddle\nalpha\nbeta");
    h.call(&agent, "str_replace_editor", json!({"command": "view", "path": format!("{}/amb.txt", h.cwd())})).await;
    let multi = h.call(&agent, "str_replace_editor", json!({"command": "str_replace", "path": format!("{}/amb.txt", h.cwd()), "old_str": "alpha\nbeta", "new_str": "x"})).await;
    assert!(multi.text.contains("Multiple occurrences of old_str `alpha\nbeta` in lines [1, 4]"), "{}", multi.text);
    assert_eq!(h.read("amb.txt"), "alpha\nbeta\nmiddle\nalpha\nbeta");
    h.write("mixed.txt", "alpha\r\nbeta\nmiddle\nalpha\nbeta");
    h.call(&agent, "str_replace_editor", json!({"command": "view", "path": format!("{}/mixed.txt", h.cwd())})).await;
    let mixed = h.call(&agent, "str_replace_editor", json!({"command": "str_replace", "path": format!("{}/mixed.txt", h.cwd()), "old_str": "alpha\r\nbeta", "new_str": "replaced"})).await;
    assert!(!mixed.is_error, "{}", mixed.text);
    assert_eq!(h.read("mixed.txt"), "replaced\nmiddle\nalpha\nbeta");
    let null_new = h.call(&agent, "str_replace_editor", json!({"command": "str_replace", "path": format!("{}/mixed.txt", h.cwd()), "old_str": "middle", "new_str": null})).await;
    assert!(null_new.is_error);
    assert_eq!(null_new.text, "Error: invalid arguments: Parameter `new_str` must be omitted or contain a string for command: str_replace");
}

#[tokio::test]
async fn tool_definitions_match_the_captured_catalog() {
    if test_rg().is_none() {
        return;
    }
    let h = standard();
    assert_eq!(h.tool_names(), ["apply_patch", "edit", "glob", "grep", "read", "str_replace_editor", "write"]);
    let catalog: Value = serde_json::from_str(include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/resources/sdk-cli-catalog.json"))).unwrap();
    let tools = h.ctx.get::<Tools>("tools").unwrap().definitions();
    for definition in tools {
        let Some(captured) = catalog["tools"].get(&definition.name) else { continue };
        let mut expected = captured["parameters"].clone();
        // The capture ran with dsh-fs-sandbox mounted: drop its escalation fields.
        if let Some(properties) = expected["properties"].as_object_mut() {
            properties.remove("sandbox_permissions");
            properties.remove("justification");
        }
        assert_eq!(definition.parameters, expected, "{}", definition.name);
        if definition.name != "glob" {
            assert_eq!(Value::String(definition.description.clone()), captured["description"], "{}", definition.name);
        }
    }
}

#[test]
fn search_config_errors_follow_schemastery_and_the_original() {
    use super::search::SearchConfig;
    assert_eq!(SearchConfig::parse(&json!({})).unwrap_err(), "$.sampleOverCapGlobResults missing required value");
    assert_eq!(
        SearchConfig::parse(&json!({"sampleOverCapGlobResults": true, "graceMs": 0})).unwrap_err(),
        "tool-fs-search: graceMs must be a positive integer"
    );
    assert_eq!(
        SearchConfig::parse(&json!({"sampleOverCapGlobResults": "yes"})).unwrap_err(),
        "$.sampleOverCapGlobResults expected boolean but got yes"
    );
}

#[test]
fn glob_command_and_sampling_follow_the_original() {
    use super::search::{build_glob_command, sample_across_top_level, GlobInput};
    // Recorded with buildGlobCommand under Node.
    let argv = build_glob_command(&GlobInput { pattern: "src/lib/*.ts".into(), path: None });
    assert_eq!(&argv[..4], ["--files", "--glob=!**", "--glob={src,lib}/", "--glob=src/lib/*.ts"]);
    assert_eq!(argv.len(), 4 + 3 + 12);
    let plain = build_glob_command(&GlobInput { pattern: "*.ts".into(), path: Some("dir".into()) });
    assert_eq!(&plain[plain.len() - 2..], ["--", "dir"]);
    assert_eq!(plain[1], "--glob=*.ts");
    // rg lists paths with the host separator (`path.sep` in the original).
    let host = |s: &str| s.replace('/', super::paths::sep());
    let all: Vec<String> = ["a/1", "a/2", "b/1", "c/1", "a/3"].iter().map(|s| host(s)).collect();
    let sample = sample_across_top_level(&all, 4, ".");
    assert_eq!(sample.items, ["a/1", "a/2", "b/1", "c/1"].map(host));
    assert_eq!((sample.shown, sample.total), (3, 3));
}

#[test]
fn hunk_diffs_match_jsdiff_recordings() {
    // Recorded with computeHunkDiffs (tool-fs/src/diff.ts, jsdiff 9) under Node:
    // dsh-rust-port-checks/core-fs/node/diff.mts.
    let cases: [(&str, &str); 8] = [
        ("a\nb\nc\n", "a\nB\nc\n"),
        ("", "x\n"),
        ("x", ""),
        ("1\n2\n3\n4\n5\n6\n7\n8\n9\n10\n11\n12\n", "1\nX\n3\n4\n5\n6\n7\n8\n9\n10\nY\n12\n"),
        ("a\r\nb\r\n", "a\r\nc\r\n"),
        ("no newline", "no newline\n"),
        ("same\n", "same\n"),
        ("p\nq\nr\ns\nt\nu\nv\nw\n", "q\nr\nINS\ns\nt\nu\nv\nw\nz\n"),
    ];
    let expected: Value = serde_json::from_str(r#"[[{"path":"/f","oldText":"a\nb\nc","newText":"a\nB\nc"}],[{"path":"/f","oldText":null,"newText":"x"}],[{"path":"/f","oldText":"x","newText":""}],[{"path":"/f","oldText":"1\n2\n3\n4\n5","newText":"1\nX\n3\n4\n5"},{"path":"/f","oldText":"8\n9\n10\n11\n12","newText":"8\n9\n10\nY\n12"}],[{"path":"/f","oldText":"a\r\nb\r","newText":"a\r\nc\r"}],[{"path":"/f","oldText":"no newline","newText":"no newline"}],[],[{"path":"/f","oldText":"p\nq\nr\ns\nt\nu\nv\nw","newText":"q\nr\nINS\ns\nt\nu\nv\nw\nz"}]]"#).unwrap();
    for (index, (before, after)) in cases.iter().enumerate() {
        let actual = super::diff::diffs_json(&super::diff::compute_hunk_diffs("/f", before, after));
        assert_eq!(actual, expected[index], "case {index}");
    }
}

#[test]
fn fs_patch_parse_and_apply_match_node_recordings() {
    // Recorded with parsePatch/applyHunks (packages/fs/fs-patch/src) under tsx:
    // dsh-rust-port-checks/core-fs/node/patch.mts. Covers the reused crate::fs_patch.
    use crate::fs_patch::{apply_hunks, parse_patch, PatchOperation};
    let units = |text: &str| text.encode_utf16().collect::<Vec<u16>>();
    let parses = [
        "*** Begin Patch\n*** Add File: a.txt\n+x\n*** End Patch",
        "*** Begin Patch\r\n*** Update File: a.txt\r\n*** Move to: b.txt\r\n@@ ctx\r\n a\r\n-b\r\n+c\r\n*** End of File\r\n*** End Patch\r\n",
        "<<'EOF'\n*** Begin Patch\n*** Delete File: d.txt\n*** End Patch\nEOF",
        "*** Begin Patch\n*** Frobnicate: a\n*** End Patch",
        "no header",
        "*** Begin Patch\n*** Update File: a.txt\n*** End Patch",
        "  *** Begin Patch\n*** Add File: x\n+1\n*** End Patch  ",
    ];
    let expected: Value = serde_json::from_str(r#"[[{"kind":"add","path":"a.txt","lineNumber":2,"content":"x\n"}],[{"kind":"update","path":"a.txt","lineNumber":2,"hunks":[{"lineNumber":4,"oldLines":["a","b"],"newLines":["a","c"],"isEndOfFile":true,"context":"ctx"}],"moveTo":"b.txt"}],[{"kind":"delete","path":"d.txt","lineNumber":3}],{"error":"Invalid patch at line 2: Expected an Add File, Delete File, or Update File header; added content must start with +"},{"error":"Invalid patch at line 1: Expected '*** Begin Patch'"},{"error":"Invalid patch at line 2: Update for 'a.txt' requires at least one hunk"},[{"kind":"add","path":"x","lineNumber":2,"content":"1\n"}],{"ok":true,"after":"one\ntwo\nTHREE\nfour\n"},{"ok":true,"after":"one\ntwo\nTHREE\nfour\n"},{"ok":false,"failure":{"hunkLineNumber":3,"stage":"context","searchStart":0,"pattern":["two"]}},{"ok":true,"after":"last\nmid\nLAST\n"}]"#).unwrap();
    let mut actual = Vec::new();
    for patch in parses {
        actual.push(match parse_patch(&units(patch)) {
            Ok(operations) => serde_json::to_value(&operations).unwrap(),
            Err(error) => json!({"error": String::from_utf16_lossy(&error.message().0)}),
        });
    }
    let hunks = |patch: &str| match parse_patch(&units(patch)).unwrap().remove(0) {
        PatchOperation::V2(update) => update.f_hunks,
        _ => unreachable!(),
    };
    let middle = hunks("*** Begin Patch\n*** Update File: f\n@@ two\n-three\n+THREE\n four\n*** End Patch");
    for before in ["one\ntwo\nthree\nfour\n", "one\ntwo\nthree  \nfour\n", "one\nzzz\n"] {
        actual.push(serde_json::to_value(apply_hunks(&units(before), &middle)).unwrap());
    }
    let eof = hunks("*** Begin Patch\n*** Update File: f\n@@\n-last\n+LAST\n*** End of File\n*** End Patch");
    actual.push(serde_json::to_value(apply_hunks(&units("last\nmid\nlast\n"), &eof)).unwrap());
    for (index, (got, want)) in actual.iter().zip(expected.as_array().unwrap()).enumerate() {
        assert_eq!(&super::schema::js_json(got.clone()), want, "case {index}");
    }
    assert_eq!(actual.len(), expected.as_array().unwrap().len());
}

#[tokio::test]
async fn observation_gate_follows_policy_spec() {
    // packages/fs/fs-observation-policy/tests/policy.spec.ts, on the gate itself.
    use super::observation::ObservedStateGate;
    use super::service::{FsActor, FsObservation, FsTarget, FsWriteIntent};
    let h = standard();
    let a = h.agent("s-owner-a").await;
    let b = h.agent("s-owner-b").await;
    let gate = ObservedStateGate::default();
    let target = FsTarget { target_key: "k:a.txt".into(), display_path: "a.txt".into() };
    let by = |agent: &AgentRef| FsActor { agent: Some(agent.clone()), call_id: None, tool_name: None };
    let nobody = FsActor { agent: None, call_id: None, tool_name: None };
    let present = |v: &str| FsObservation::Present(v.to_owned());

    assert_eq!(gate.write_intent(&target, &by(&a)), FsWriteIntent::CreateIfAbsent);
    assert_eq!(gate.write_intent(&target, &nobody), FsWriteIntent::CreateIfAbsent);
    let unread = gate.edit_intent(&target, &by(&a)).unwrap_err();
    assert_eq!((unread.code.as_str(), unread.message.as_str()), ("FS_NOT_OBSERVED", "edit requires reading \"a.txt\" first"));
    assert_eq!(gate.delete_intent(&target, &nobody).unwrap_err().message, "delete requires reading \"a.txt\" first");

    gate.observe(&target, &present("v0"), &nobody);
    assert_eq!(gate.edit_intent(&target, &by(&a)).unwrap_err().code.as_str(), "FS_NOT_OBSERVED");

    gate.observe(&target, &present("v7"), &by(&a));
    assert_eq!(gate.write_intent(&target, &by(&a)), FsWriteIntent::ReplaceIfVersion("v7".into()));
    assert_eq!(gate.edit_intent(&target, &by(&a)).unwrap(), "v7");
    // Owner A observing does not grant owner B.
    assert_eq!(gate.edit_intent(&target, &by(&b)).unwrap_err().code.as_str(), "FS_NOT_OBSERVED");
    gate.observe(&target, &present("v1"), &by(&b));
    assert_eq!(gate.edit_intent(&target, &by(&b)).unwrap(), "v1");
    assert_eq!(gate.edit_intent(&target, &by(&a)).unwrap(), "v7");

    gate.observe(&target, &FsObservation::Absent, &by(&a));
    assert_eq!(gate.write_intent(&target, &by(&a)), FsWriteIntent::CreateIfAbsent);
    let absent = gate.edit_intent(&target, &by(&a)).unwrap_err();
    assert_eq!((absent.code.as_str(), absent.message.as_str()), ("FS_NOT_FOUND", "cannot edit \"a.txt\": not found"));
    gate.observe(&target, &present("v2"), &by(&a));
    assert_eq!(gate.delete_intent(&target, &by(&a)).unwrap(), "v2");

    gate.clear();
    assert_eq!(gate.edit_intent(&target, &by(&a)).unwrap_err().code.as_str(), "FS_NOT_OBSERVED");
}

// ------------------------------------------------- fs-sandbox (fs-sandbox.spec.ts, containment.spec.ts)

mod fs_sandbox_cases {
    use super::*;
    use crate::plugins::fs::fs_sandbox::is_path_under;
    use crate::plugins::fs::service::{FsEditRequest, FsError, FsMoveOptions, FsService, FsTarget, WriteOperation};
    use crate::plugins::permissions::sandbox::{SandboxExecutionPolicy, SandboxMode};
    use crate::plugins::permissions::sandbox_policy::{set_sandbox_mode, SandboxPolicyService};
    use std::path::Path;

    /// fs-sandbox.spec.ts `beforeEach`: `ws` and `out` are siblings under a
    /// base outside every automatic temp grant (`test_scratch`), so
    /// containment denials are meaningful.
    struct Boxed {
        h: Harness,
        ws: String,
        out: String,
    }

    fn boot(mode: &str) -> Boxed {
        let h = host(&[]);
        let ws = h.cwd();
        let base = dunce::canonicalize(h.dir.path()).unwrap();
        crate::plugins::fs::assert_workspace_outside_temp(&base);
        let out = base.join("out").to_string_lossy().into_owned();
        std::fs::create_dir_all(&out).unwrap();
        h.mount("@deepseek-ai/dsh-sandbox-policy", json!({"mode": mode, "workspaceRoot": ws}));
        h.mount("@deepseek-ai/dsh-fs-sandbox", json!({"cwd": ws}));
        Boxed { h, ws, out }
    }

    impl Boxed {
        fn fs(&self) -> Arc<FsService> {
            self.h.ctx.get::<FsService>("fs").unwrap()
        }
        fn target(&self, path: &str) -> FsTarget {
            self.fs().resolve(path, None, None).unwrap()
        }
        fn write(&self, path: &str, content: &str, policy: Option<&SandboxExecutionPolicy>) -> Result<WriteOperation, &'static str> {
            self.fs()
                .write_text(&self.target(path), content, None, None, policy)
                .map(|outcome| outcome.operation)
                .map_err(|error| error.foreign.map_or(error.code.as_str(), |foreign| foreign.code))
        }
        fn policy(&self, mode: SandboxMode, extra: Option<Vec<String>>) -> SandboxExecutionPolicy {
            SandboxExecutionPolicy { mode, workspace_root: self.ws.clone(), additional_writable_roots: extra, session_id: None }
        }
    }

    fn exists(path: &str) -> bool {
        Path::new(path).symlink_metadata().is_ok()
    }

    #[cfg(unix)] // POSIX paths and symlinks
    #[test]
    fn containment_spec() {
        let base = tempfile::Builder::new().prefix("fssbx-containment-").tempdir_in(scratch()).unwrap();
        let base = dunce::canonicalize(base.path()).unwrap().to_string_lossy().into_owned();
        assert!(is_path_under(&base, &base, true).unwrap());
        assert!(is_path_under(&format!("{base}/child"), &base, true).unwrap());
        assert!(is_path_under(&base, "/", true).unwrap());
        assert!(is_path_under(&format!("{}/child", base.to_uppercase()), &base.to_lowercase(), false).unwrap());
        std::fs::create_dir(format!("{base}/real")).unwrap();
        std::os::unix::fs::symlink(format!("{base}/real"), format!("{base}/alias")).unwrap();
        assert!(is_path_under(&format!("{base}/real/missing/file.txt"), &format!("{base}/alias"), true).unwrap());
        std::fs::create_dir(format!("{base}/allowed")).unwrap();
        std::fs::create_dir(format!("{base}/outside")).unwrap();
        assert!(!is_path_under(&format!("{base}/outside/file.txt"), &format!("{base}/allowed"), true).unwrap());
        assert!(!is_path_under(&format!("{base}/outside/file.txt"), &format!("{base}/missing-root"), true).unwrap());
        std::fs::write(format!("{base}/blocker"), "not a directory").unwrap();
        assert!(!is_path_under(&format!("{base}/blocker/child.txt"), &format!("{base}/allowed"), true).unwrap());
        std::fs::create_dir(format!("{base}/root")).unwrap();
        std::os::unix::fs::symlink(format!("{base}/loop"), format!("{base}/loop")).unwrap();
        let error = is_path_under(&format!("{base}/loop"), &format!("{base}/root"), true).unwrap_err();
        assert_eq!(error.code.as_str(), "FS_IO_ERROR");
        assert!(error.foreign.is_none());
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[cfg(unix)] // POSIX paths and symlinks
    #[test]
    fn read_only_denies_every_mutation_and_allows_reads() {
        let b = boot("read-only");
        assert_eq!(b.fs().sandbox_mode(), Some(SandboxMode::ReadOnly));
        let path = format!("{}/denied.txt", b.ws);
        let denied = b.fs().write_text(&b.target(&path), "x", None, None, None).unwrap_err();
        assert_eq!((denied.code.as_str(), denied.message.as_str()), ("FS_SANDBOX_DENIED", &*format!("cannot write \"{path}\": file access denied under read-only mode")));
        assert!(!exists(&path));
        let bin = format!("{}/denied.bin", b.ws);
        assert_eq!(b.fs().write_bytes(&b.target(&bin), &[1, 2], None, None, None).unwrap_err().code.as_str(), "FS_SANDBOX_DENIED");
        assert!(!exists(&bin));
        let existing = format!("{}/existing.txt", b.ws);
        std::fs::write(&existing, "original").unwrap();
        let edit = FsEditRequest { old_string: "original".into(), new_string: "x".into(), replace_all: false };
        assert_eq!(b.fs().edit_text(&b.target(&existing), &edit, None, None, None).unwrap_err().code.as_str(), "FS_SANDBOX_DENIED");
        assert_eq!(b.fs().read_text(&b.target(&existing), None).unwrap(), "original");
        // Per-call stamps: workspace-write for one call, danger-full-access anywhere.
        let escalated = format!("{}/escalated.txt", b.ws);
        assert_eq!(b.write(&escalated, "granted", Some(&b.policy(SandboxMode::WorkspaceWrite, None))), Ok(WriteOperation::Create));
        assert_eq!(b.write(&format!("{}/plain.txt", b.ws), "x", None), Err("FS_SANDBOX_DENIED"));
        let full = format!("{}/granted-full.txt", b.out);
        assert_eq!(b.write(&full, "full", Some(&b.policy(SandboxMode::DangerFullAccess, None))), Ok(WriteOperation::Create));
        assert_eq!(std::fs::read_to_string(full).unwrap(), "full");
    }

    #[cfg(unix)] // POSIX paths and symlinks
    #[test]
    fn workspace_write_contains_mutations() {
        let b = boot("workspace-write");
        assert_eq!(b.fs().sandbox_mode(), Some(SandboxMode::WorkspaceWrite));
        let nested = format!("{}/nested/ok.txt", b.ws);
        assert_eq!(b.write(&nested, "inside", None), Ok(WriteOperation::Create));
        assert_eq!(std::fs::read_to_string(&nested).unwrap(), "inside");
        let bin = format!("{}/nested/ok.bin", b.ws);
        b.fs().write_bytes(&b.target(&bin), &[0x00, 0xff], None, None, None).unwrap();
        assert_eq!(std::fs::read(&bin).unwrap(), [0x00, 0xff]);
        let escape_bin = format!("{}/escape.bin", b.out);
        assert_eq!(b.fs().write_bytes(&b.target(&escape_bin), &[1], None, None, None).unwrap_err().code.as_str(), "FS_SANDBOX_DENIED");
        assert!(!exists(&escape_bin));
        // The platform temp area is a writable root.
        let temp = tempfile::Builder::new().prefix("dsh-fssbx-tmp-").tempdir().unwrap();
        let temp_file = format!("{}/temp.txt", temp.path().to_string_lossy());
        assert_eq!(b.write(&temp_file, "temp", None), Ok(WriteOperation::Create));
        // Outside, `..`, symlink escapes.
        let escape = format!("{}/escape.txt", b.out);
        let denied = b.fs().write_text(&b.target(&escape), "x", None, None, None).unwrap_err();
        assert_eq!(denied.message, format!("cannot write \"{escape}\": file access denied under workspace-write mode"));
        assert!(!exists(&escape));
        assert_eq!(b.write(&format!("{}/../sibling-escape.txt", b.ws), "x", None), Err("FS_SANDBOX_DENIED"));
        std::os::unix::fs::symlink(&b.out, format!("{}/link", b.ws)).unwrap();
        assert_eq!(b.write(&format!("{}/link/f.txt", b.ws), "x", None), Err("FS_SANDBOX_DENIED"));
        assert!(!exists(&format!("{}/f.txt", b.out)));
        assert_eq!(b.write(&format!("{}/link/newdir/deep.txt", b.ws), "x", None), Err("FS_SANDBOX_DENIED"));
        assert!(!exists(&format!("{}/newdir", b.out)));
        // Edits.
        let outside_file = format!("{}/file.txt", b.out);
        std::fs::write(&outside_file, "original").unwrap();
        let edit = FsEditRequest { old_string: "original".into(), new_string: "x".into(), replace_all: false };
        assert_eq!(b.fs().edit_text(&b.target(&outside_file), &edit, None, None, None).unwrap_err().code.as_str(), "FS_SANDBOX_DENIED");
        assert_eq!(std::fs::read_to_string(&outside_file).unwrap(), "original");
        let inside_file = format!("{}/edit.txt", b.ws);
        std::fs::write(&inside_file, "original").unwrap();
        let changed = FsEditRequest { old_string: "original".into(), new_string: "changed".into(), replace_all: false };
        assert_eq!(b.fs().edit_text(&b.target(&inside_file), &changed, None, None, None).unwrap().after, "changed");
        // TOCTOU direction: the fresh identity is mutated, not the stale key.
        let landed = format!("{}/landed.txt", b.ws);
        let stale = FsTarget { display_path: landed.clone(), target_key: format!("{}/escaped.txt", b.out) };
        b.fs().write_text(&stale, "inside", None, None, None).unwrap();
        assert_eq!(std::fs::read_to_string(&landed).unwrap(), "inside");
        assert!(!exists(&format!("{}/escaped.txt", b.out)));
        // The root itself passes the fence and fails on file type.
        assert_eq!(b.write(&b.ws.clone(), "x", None), Err("FS_NOT_REGULAR_FILE"));
    }

    #[cfg(unix)] // POSIX paths and symlinks
    #[test]
    fn invalid_grants_surface_the_sandbox_error() {
        let b = boot("workspace-write");
        let file = format!("{}/file.txt", b.out);
        std::fs::write(&file, "file").unwrap();
        let blocked = format!("{}/blocked.txt", b.ws);
        let base = Path::new(&b.out).parent().unwrap().to_string_lossy().into_owned();
        for invalid in [format!("{base}/missing"), file.clone(), format!("{file}/child")] {
            let policy = b.policy(SandboxMode::WorkspaceWrite, Some(vec![b.out.clone(), invalid]));
            let error = b.fs().write_text(&b.target(&blocked), "blocked", None, None, Some(&policy)).unwrap_err();
            assert_eq!(error.foreign.map(|f| f.code), Some("SANDBOX_INVALID_ROOT"), "{}", error.message);
            assert!(!exists(&blocked));
        }
        let extra = format!("{}/extra", b.ws);
        std::fs::create_dir(&extra).unwrap();
        let policy = b.policy(SandboxMode::WorkspaceWrite, Some(vec![extra.clone()]));
        assert_eq!(b.write(&format!("{extra}/before.txt"), "allowed", Some(&policy)), Ok(WriteOperation::Create));
        std::fs::remove_dir_all(&extra).unwrap();
        std::os::unix::fs::symlink(&b.out, &extra).unwrap();
        assert_eq!(b.write(&format!("{}/escape.txt", b.out), "denied", Some(&policy)), Err("SANDBOX_INVALID_ROOT"));
        assert!(!exists(&format!("{}/escape.txt", b.out)));
    }

    #[tokio::test]
    async fn session_grants_and_modes_apply_until_unloaded() {
        let b = boot("workspace-write");
        let first = b.h.agent("memory-first").await;
        let second = b.h.agent("memory-second").await;
        let service = b.h.ctx.get::<SandboxPolicyService>("sandboxPolicy").unwrap();
        let path = format!("{}/memory.txt", b.out);
        let resolve = |agent: &AgentRef| service.resolve(Some(agent), None).unwrap();
        let edit = |agent: &AgentRef| {
            let request = FsEditRequest { old_string: "memory".into(), new_string: "edited".into(), replace_all: false };
            b.fs().edit_text(&b.target(&path), &request, None, None, Some(&resolve(agent))).map_err(|e| e.code.as_str())
        };
        assert_eq!(b.write(&path, "denied", Some(&resolve(&first))), Err("FS_SANDBOX_DENIED"));
        let grant = service.register_writable_root(&b.h.ctx, &first, &b.out).unwrap();
        assert!(b.write(&path, "memory", Some(&resolve(&first))).is_ok());
        assert_eq!(b.write(&path, "other session", Some(&resolve(&second))), Err("FS_SANDBOX_DENIED"));
        assert_eq!(edit(&second).unwrap_err(), "FS_SANDBOX_DENIED");
        edit(&first).unwrap();
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "edited");
        set_sandbox_mode(&first, SandboxMode::ReadOnly).unwrap();
        assert_eq!(b.write(&path, "read-only", Some(&resolve(&first))), Err("FS_SANDBOX_DENIED"));
        assert_eq!(edit(&first).unwrap_err(), "FS_SANDBOX_DENIED");
        set_sandbox_mode(&first, SandboxMode::WorkspaceWrite).unwrap();
        assert!(b.write(&path, "updated", Some(&resolve(&first))).is_ok());
        grant.dispose();
        assert_eq!(b.write(&path, "revoked", Some(&resolve(&first))), Err("FS_SANDBOX_DENIED"));
        assert_eq!(edit(&first).unwrap_err(), "FS_SANDBOX_DENIED");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "updated");
    }

    #[cfg(unix)] // POSIX paths and symlinks
    #[test]
    fn filesystem_root_workspace_grants_the_volume() {
        let h = host(&[]);
        let ws = h.cwd();
        h.mount("@deepseek-ai/dsh-sandbox-policy", json!({"mode": "workspace-write", "workspaceRoot": "/"}));
        h.mount("@deepseek-ai/dsh-fs-sandbox", json!({"cwd": ws}));
        let fs = h.ctx.get::<FsService>("fs").unwrap();
        let path = format!("{}/anywhere.txt", dunce::canonicalize(h.dir.path()).unwrap().to_string_lossy());
        fs.write_text(&fs.resolve(&path, None, None).unwrap(), "anywhere", None, None, None).unwrap();
        assert_eq!(std::fs::read_to_string(path).unwrap(), "anywhere");
    }

    #[test]
    fn danger_full_access_writes_anywhere() {
        let b = boot("danger-full-access");
        let path = format!("{}/free.txt", b.out);
        assert_eq!(b.write(&path, "free", None), Ok(WriteOperation::Create));
        assert_eq!(std::fs::read_to_string(path).unwrap(), "free");
    }

    /// fs-sandbox.spec.ts "registers as ctx.fs and unregisters cleanly from a
    /// child fiber": disposing the provider's fiber withdraws `fs`, and a
    /// remount below it registers a working one again.
    #[test]
    fn provider_disposes_and_remounts_cleanly() {
        let h = host(&[]);
        let ws = h.cwd();
        h.mount("@deepseek-ai/dsh-sandbox-policy", json!({"mode": "workspace-write", "workspaceRoot": ws}));
        let mount = || {
            let fiber = h.ctx.plugin(package("@deepseek-ai/dsh-fs-sandbox"), json!({"cwd": ws}), Scope::default()).expect("plugin");
            assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
            fiber
        };
        let fiber = mount();
        assert!(h.ctx.get::<FsService>("fs").is_some());
        fiber.stop(&h.ctx);
        assert!(h.ctx.get::<FsService>("fs").is_none());
        let _remounted = mount();
        let fs = h.ctx.get::<FsService>("fs").unwrap();
        let path = Path::new(&ws).join("remounted.txt").to_string_lossy().into_owned();
        fs.write_text(&fs.resolve(&path, None, None).unwrap(), "again", None, None, None).unwrap();
        assert_eq!(std::fs::read_to_string(path).unwrap(), "again");
    }

    #[test]
    fn patch_delete_and_move_are_fenced_in_every_mode() {
        use crate::fs_patch::parse_patch;
        let hunk_patch = "*** Begin Patch\n*** Update File: f\n@@\n-source\n+patched\n*** End Patch";
        let units: Vec<u16> = hunk_patch.encode_utf16().collect();
        let hunks = match parse_patch(&units).unwrap().remove(0) {
            crate::fs_patch::PatchOperation::V2(update) => update.f_hunks,
            _ => unreachable!(),
        };
        let none = FsMoveOptions { hunks: None, expected_source: None, expected_destination: None };
        for mode in ["read-only", "workspace-write", "danger-full-access"] {
            let b = boot(mode);
            let source_path = format!("{}/source", b.ws);
            let outside_path = format!("{}/file", b.out);
            std::fs::write(&source_path, "source\n").unwrap();
            std::fs::write(&outside_path, "outside\n").unwrap();
            let (source, out) = (b.target(&source_path), b.target(&outside_path));
            let fs = b.fs();
            let code = |error: FsError| error.code.as_str();
            match mode {
                "read-only" => {
                    assert_eq!(code(fs.patch_text(&source, &hunks, None, None, None).unwrap_err()), "FS_SANDBOX_DENIED");
                    assert_eq!(code(fs.delete_file(&source, None, None, None).unwrap_err()), "FS_SANDBOX_DENIED");
                    assert_eq!(code(fs.move_file(&source, &out, &none, None, None).unwrap_err()), "FS_SANDBOX_DENIED");
                    assert_eq!(std::fs::read_to_string(&source_path).unwrap(), "source\n");
                }
                "workspace-write" => {
                    assert_eq!(code(fs.move_file(&source, &out, &none, None, None).unwrap_err()), "FS_SANDBOX_DENIED");
                    assert_eq!(code(fs.move_file(&out, &source, &none, None, None).unwrap_err()), "FS_SANDBOX_DENIED");
                    assert_eq!(code(fs.patch_text(&out, &[], None, None, None).unwrap_err()), "FS_SANDBOX_DENIED");
                    assert_eq!(code(fs.delete_file(&out, None, None, None).unwrap_err()), "FS_SANDBOX_DENIED");
                    assert_eq!(std::fs::read_to_string(&source_path).unwrap(), "source\n");
                    assert_eq!(std::fs::read_to_string(&outside_path).unwrap(), "outside\n");
                    assert_eq!(fs.patch_text(&source, &hunks, None, None, None).unwrap().after, "patched\n");
                    let destination = b.target(&format!("{}/moved", b.ws));
                    assert!(fs.move_file(&source, &destination, &none, None, None).unwrap().source_failure.is_none());
                    assert_eq!(fs.delete_file(&destination, None, None, None).unwrap().before.as_deref(), Some("patched\n"));
                }
                _ => {
                    assert_eq!(fs.patch_text(&source, &hunks, None, None, None).unwrap().after, "patched\n");
                    assert!(fs.move_file(&source, &out, &none, None, None).unwrap().source_failure.is_none());
                    assert_eq!(std::fs::read_to_string(&outside_path).unwrap(), "patched\n");
                    assert_eq!(fs.delete_file(&out, None, None, None).unwrap().before.as_deref(), Some("patched\n"));
                }
            }
        }
    }
}

// ------------------------------------------- dsh-tool-call-timeout-policy

/// The tool sees its signal abort at the deadline, settles, and the result
/// becomes `TOOL_TIMEOUT`; a caller abort keeps the tool's own result.
#[tokio::test]
async fn the_search_deadline_replaces_only_its_own_timeout() {
    use super::search::with_deadline;
    use crate::plugin_host::registries::tools::ToolInvocation;
    let h = standard();
    let agent = h.agent("s-deadline").await;
    let invocation = |signal| ToolInvocation {
        agent: agent.clone(),
        turn: 1,
        step: 1,
        call_id: "c".into(),
        name: "glob".into(),
        arguments: Value::Null,
        call_seq: 0,
        signal,
    };
    let settle = |call: ToolInvocation| async move {
        let mut signal = call.signal.clone();
        let _ = signal.wait_for(|aborted| *aborted).await;
        super::schema::ToolFailure::named("glob was aborted before completion (tool timeout or caller cancellation)", "SearchError", "SEARCH_ABORTED").outcome()
    };
    let (_keep, signal) = watch::channel(false);
    let timed = with_deadline(invocation(signal), 20.0, settle).await.unwrap_err();
    assert!(timed.is_error);
    assert_eq!(timed.content[0]["text"], "Error: tool call timed out after 20ms");

    let (caller, signal) = watch::channel(false);
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
        let _ = caller.send(true);
    });
    let cancelled = with_deadline(invocation(signal), 60_000.0, settle).await.unwrap();
    assert_eq!(cancelled.content[0]["text"], "Error: glob was aborted before completion (tool timeout or caller cancellation)");

    let (_keep, signal) = watch::channel(false);
    let quick = with_deadline(invocation(signal), 60_000.0, |_call| async {
        crate::plugin_host::registries::tools::ToolOutcome { content: vec![json!({"type": "text", "text": "ok"})], is_error: false, meta: None, ..crate::plugin_host::registries::tools::ToolOutcome::default() }
    })
    .await
    .unwrap();
    assert_eq!(quick.content[0]["text"], "ok");

    // `deadline()` refuses a budget outside the timer range before dispatch.
    let (_keep, signal) = watch::channel(false);
    let dispatched = std::sync::atomic::AtomicBool::new(false);
    let refused = with_deadline(invocation(signal), 2_147_483_648.0, |_call| async {
        dispatched.store(true, std::sync::atomic::Ordering::SeqCst);
    })
    .await
    .unwrap_err();
    assert!(!dispatched.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(
        refused.content[0]["text"],
        "Error: deadline timeoutMs must be a positive finite number no greater than 2147483647"
    );
    let (_keep, signal) = watch::channel(false);
    assert!(with_deadline(invocation(signal), 2_147_483_647.0, |_call| async {}).await.is_ok());
}

/// A Session whose directory moved (`ctx.workingDirectory.ensure`): the
/// tools resolve and search there, not in the agent's initial directory, and
/// an `ensure` rejection is the tool's error.
#[cfg(unix)]
struct Moved(std::sync::Mutex<Result<String, String>>);

#[cfg(unix)]
impl WorkingDirectoryRead for Moved {
    fn get(&self, _agent: &dyn AgentHandle) -> String {
        self.0.lock().unwrap().clone().unwrap_or_default()
    }
    fn ensure<'a>(&'a self, _agent: &'a AgentRef, _signal: Option<Signal>) -> crate::plugin_host::BoxFuture<'a, Result<String, String>> {
        let current = self.0.lock().unwrap().clone();
        Box::pin(async move { current })
    }
    fn set<'a>(&'a self, _agent: &'a AgentRef, _path: &'a str, _signal: Option<Signal>) -> crate::plugin_host::BoxFuture<'a, Result<String, String>> {
        Box::pin(async { Err("unused".into()) })
    }
}

#[cfg(unix)] // POSIX-path snapshot
#[tokio::test]
async fn tools_follow_the_session_directory() {
    let moved = Arc::new(Moved(std::sync::Mutex::new(Err("unset".into()))));
    let h = host_with(
        &[
            ("@deepseek-ai/dsh-fs-local", json!({})),
            ("@deepseek-ai/dsh-fs-observation-policy", json!({})),
            ("@deepseek-ai/dsh-tool-fs", json!({})),
            ("@deepseek-ai/dsh-tool-fs-search", json!({"sampleOverCapGlobResults": false})),
        ],
        Some(moved.clone() as WorkingDirectoryService),
    );
    h.write("sub/inner.txt", "needle\n");
    h.write("top.txt", "needle\n");
    *moved.0.lock().unwrap() = Ok(format!("{}/sub", h.cwd()));
    let agent = h.agent("s-cd").await;
    let read = h.call(&agent, "read", json!({"file_path": "inner.txt"})).await;
    assert!(!read.is_error, "{}", read.text);
    assert_eq!(read.meta["path"], json!("{{cwd}}/sub/inner.txt"));
    let written = h.call(&agent, "write", json!({"file_path": "made.txt", "content": "x"})).await;
    assert_eq!(written.meta["path"], json!("{{cwd}}/sub/made.txt"), "{}", written.text);
    if test_rg().is_some() {
        let grep = h.call(&agent, "grep", json!({"pattern": "needle"})).await;
        assert_eq!(grep.text, "Found 1 match\n\ninner.txt\nLine 1: needle");
    }
    *moved.0.lock().unwrap() = Err("cannot access the working directory".into());
    let rejected = h.call(&agent, "read", json!({"file_path": "inner.txt"})).await;
    assert!(rejected.is_error);
    assert_eq!(rejected.text, "Error: cannot access the working directory");
    if test_rg().is_some() {
        let grep = h.call(&agent, "glob", json!({"pattern": "*"})).await;
        assert_eq!(grep.text, "Error: cannot access the working directory");
    }
}

// ------------------------------------------------- read_image (read-image.spec.ts)

mod read_image_cases {
    use super::*;
    use crate::plugin_host::Fiber;
    use base64::Engine;

    /// 1x1 red PNG.
    const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4z8AAAAMBAQDJ/pLvAAAAAElFTkSuQmCC";
    /// 1x1 red GIF (GIF89a).
    const GIF_1X1: &str = "R0lGODlhAQABAIAAAAAAAP///yH5BAEAAAAALAAAAAABAAEAAAIBRAA7";

    fn bytes(base64: &str) -> Vec<u8> {
        base64::engine::general_purpose::STANDARD.decode(base64).unwrap()
    }

    impl Harness {
        fn mount_fiber(&self, name: &str, config: Value) -> Arc<Fiber> {
            let fiber = self.ctx.plugin(package(name), config, Scope::default()).expect("plugin");
            assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
            fiber
        }
        fn store_config(&self) -> Value {
            json!({"dshHome": self.dir.path().join("dsh-home").to_string_lossy()})
        }
    }

    /// `setup()`: local filesystem, observation policy, attachment store and tool-fs.
    fn setup(tool_fs: Value) -> (Harness, Arc<Fiber>) {
        let h = host(&[("@deepseek-ai/dsh-fs-local", json!({})), ("@deepseek-ai/dsh-fs-observation-policy", json!({}))]);
        let store = h.mount_fiber("@deepseek-ai/dsh-attachment-local", h.store_config());
        h.mount("@deepseek-ai/dsh-tool-fs", tool_fs);
        (h, store)
    }

    /// `agentOn(model)`: the Session's request header routes `visual/<model>`.
    async fn agent_on(h: &Harness, id: &str, model: Option<&str>) -> AgentRef {
        let agent = h.agent(id).await;
        if let Some(model) = model {
            agent
                .append(
                    "request/header",
                    json!({"reason": "initial", "header": {"config": {"provider": "visual", "model": model}}}),
                    None,
                    false,
                )
                .unwrap();
        }
        agent
    }

    fn names(h: &Harness) -> Vec<String> {
        let mut names = h.tool_names();
        names.sort();
        names
    }

    /// registration surface: image-only registration follows the store.
    #[tokio::test]
    async fn registration_follows_the_attachment_store() {
        let h = host(&[("@deepseek-ai/dsh-fs-local", json!({})), ("@deepseek-ai/dsh-fs-observation-policy", json!({}))]);
        let store = h.mount_fiber("@deepseek-ai/dsh-attachment-local", h.store_config());
        let tool_fs = h.mount_fiber("@deepseek-ai/dsh-tool-fs", json!({"read": false, "write": false, "edit": false}));
        assert_eq!(names(&h), ["read_image"]);
        store.stop(&h.ctx);
        assert!(names(&h).is_empty());
        let remounted = h.mount_fiber("@deepseek-ai/dsh-attachment-local", h.store_config());
        assert_eq!(names(&h), ["read_image"]);
        tool_fs.stop(&h.ctx);
        assert!(names(&h).is_empty());
        remounted.stop(&h.ctx);

        let (h, store) = setup(json!({}));
        assert_eq!(names(&h), ["apply_patch", "edit", "read", "read_image", "write"]);
        store.stop(&h.ctx);
        assert_eq!(names(&h), ["apply_patch", "edit", "read", "write"]);

        let (h, _store) = setup(json!({"readImage": false}));
        assert_eq!(names(&h), ["apply_patch", "edit", "read", "write"]);

        // No attachment store: the tool never registers.
        let h = host(&[("@deepseek-ai/dsh-fs-local", json!({})), ("@deepseek-ai/dsh-tool-fs", json!({}))]);
        assert_eq!(names(&h), ["apply_patch", "edit", "read", "write"]);
    }

    /// The strict image-modality gate and the argument preconditions.
    #[tokio::test]
    async fn refusals_follow_the_original() {
        let (h, _store) = setup(json!({"read": false, "write": false, "edit": false}));
        std::fs::write(h.workspace().join("red.png"), bytes(PNG_1X1)).unwrap();
        // No request header. The original would fall back to
        // `agent.options.provider/model`, which `AgentHandle` does not expose
        // (recorded known difference), so the port refuses the route here.
        let no_route = agent_on(&h, "s-img-no-route", None).await;
        let out = h.call(&no_route, "read_image", json!({"file_path": "red.png"})).await;
        assert!(out.is_error);
        assert_eq!(out.text, "Error: cannot read \"red.png\" as an image: the current model route could not be resolved");
        let routed = agent_on(&h, "s-img-routed", Some("vision-model")).await;
        // Interim (spine ask D): the port's llm reports no modalities, which
        // the original refuses like a model without image input.
        let out = h.call(&routed, "read_image", json!({"file_path": "red.png"})).await;
        assert_eq!(out.text, "Error: cannot read \"red.png\" as an image: model \"vision-model\" does not declare image input; switch to an image-capable model to read images");
        let empty = h.call(&routed, "read_image", json!({"file_path": "   "})).await;
        assert_eq!(empty.text, "Error: invalid arguments: file_path must be a non-empty string");
        let text_file = h.call(&routed, "read_image", json!({"file_path": "notes.txt"})).await;
        assert_eq!(text_file.text, "Error: cannot read \"notes.txt\": the .txt extension does not declare a supported image format; read_image accepts PNG/JPEG/WebP/GIF files, including extension-less files in those formats");
    }

    /// Durable commit and rendering, with the modality lookup stubbed
    /// (`inputModalities: ['text', 'image']`) in place of spine ask D.
    #[cfg(unix)] // POSIX-path envelope
    #[tokio::test]
    async fn commits_and_renders_the_image() {
        use crate::plugins::fs::read_image::tests_support::MODALITIES;
        let (h, _store) = setup(json!({"read": false, "write": false, "edit": false}));
        std::fs::write(h.workspace().join("red.png"), bytes(PNG_1X1)).unwrap();
        std::fs::write(h.workspace().join("red.gif"), bytes(GIF_1X1)).unwrap();
        std::fs::write(h.workspace().join("noimage"), b"plain text").unwrap();
        MODALITIES.lock().unwrap().insert("stub-vision".into(), vec!["text".into(), "image".into()]);
        MODALITIES.lock().unwrap().insert("stub-text".into(), vec!["text".into()]);
        let agent = agent_on(&h, "s-img", Some("stub-vision")).await;
        let png = h.call(&agent, "read_image", json!({"file_path": "red.png"})).await;
        let gif = h.call(&agent, "read_image", json!({"file_path": "red.gif"})).await;
        let sniffed = h.call(&agent, "read_image", json!({"file_path": "noimage"})).await;
        let text_agent = agent_on(&h, "s-img-text", Some("stub-text")).await;
        let text_only = h.call(&text_agent, "read_image", json!({"file_path": "red.png"})).await;

        assert!(!png.is_error, "{}", png.text);
        let content = &png.data["message"]["content"];
        let image = &content[1];
        assert_eq!(image["type"], "image");
        let attachment = &image["attachment"];
        assert_eq!(attachment["mediaType"], "image/png");
        assert_eq!((attachment["width"].as_u64(), attachment["height"].as_u64()), (Some(1), Some(1)));
        assert_eq!(attachment["bytes"].as_u64(), Some(bytes(PNG_1X1).len() as u64));
        assert_eq!(attachment["name"], "red.png");
        let id = attachment["attachmentId"].as_str().unwrap();
        assert!(id.len() == 71 && id.starts_with("sha256:"), "{id}");
        assert_eq!(
            png.text,
            format!("<path>{{{{cwd}}}}/red.png</path>\n<type>image</type>\n<content>\nimage/png image, 1x1 px, {} bytes\n</content>", bytes(PNG_1X1).len())
        );
        assert_eq!(png.meta, json!({"path": "{{cwd}}/red.png"}));
        // The committed object reads back verbatim through the store.
        let store = crate::plugins::attachments::attachments(&h.ctx).unwrap();
        let reference: crate::read_image::AttachmentRef = serde_json::from_value(attachment.clone()).unwrap();
        assert_eq!(store.read_image(reference, None).await.ok().unwrap().data, bytes(PNG_1X1));

        // GIF normalizes to WebP; only the source name survives.
        let attachment = &gif.data["message"]["content"][1]["attachment"];
        assert_eq!(attachment["mediaType"], "image/webp");
        assert_eq!(attachment["bytes"].as_u64(), Some(72));
        assert_eq!(attachment["name"], "red.gif");
        assert!(gif.text.contains("image/webp image, 1x1 px, 72 bytes"), "{}", gif.text);

        assert_eq!(sniffed.text, "Error: cannot read \"{{cwd}}/noimage\": the file content is not a supported image format; read_image accepts PNG/JPEG/WebP/GIF");
        assert_eq!(text_only.text, "Error: cannot read \"red.png\" as an image: model \"stub-text\" does not declare image input; switch to an image-capable model to read images");
    }
}

// ------------------------------------------------- async intent waterfalls (fs/fs index.ts:65-90)

/// `fs/*-intent` listeners are awaited: a listener may await before and
/// after `next()` (workspace-changes awaits its turn-start snapshot and
/// captures the whole file inside the chain), and an asynchronous refusal
/// fails the mutation before it touches the file.
#[tokio::test]
async fn intent_listeners_are_awaited_before_the_mutation() {
    use super::service::{
        DeleteIntentEvent, EditIntentEvent, FsActor, FsError, FsErrorCode, FsTarget, FsVersion, FsWriteIntent,
        IntentFuture, Next, WriteIntentEvent,
    };
    use std::sync::Mutex;
    let h = host(&[
        ("@deepseek-ai/dsh-fs-local", json!({})),
        ("@deepseek-ai/dsh-tool-fs", json!({})),
        ("@deepseek-ai/dsh-tool-str-replace-editor", json!({})),
    ]);
    h.write("a.txt", "before\n");
    h.write("b.txt", "keep\n");
    h.write("gone.txt", "x\n");
    let agent = h.agent("s-intents").await;
    let log: Arc<Mutex<Vec<String>>> = Arc::default();
    let gate = Arc::new(tokio::sync::Notify::new());
    let workspace = h.workspace();
    let (write_log, write_gate) = (log.clone(), gate.clone());
    h.ctx
        .on::<WriteIntentEvent>(Arc::new(move |target: FsTarget, _actor: FsActor, next: Next<FsWriteIntent>| {
            let (log, gate, workspace) = (write_log.clone(), write_gate.clone(), workspace.clone());
            Box::pin(async move {
                let intent = next().await?;
                log.lock().unwrap().push(format!("entered {} {intent:?}", target.display_path.rsplit(['/', '\\']).next().unwrap()));
                gate.notified().await;
                let captured = std::fs::read_to_string(workspace.join("a.txt")).unwrap();
                log.lock().unwrap().push(format!("captured {captured:?}"));
                Ok(intent)
            }) as IntentFuture<FsWriteIntent>
        }))
        .unwrap();
    let edit_log = log.clone();
    h.ctx
        .on::<EditIntentEvent>(Arc::new(move |target: FsTarget, _actor: FsActor, _next: Next<FsVersion>| {
            let log = edit_log.clone();
            Box::pin(async move {
                tokio::task::yield_now().await;
                log.lock().unwrap().push("edit refused".into());
                Err(FsError::new(format!("edit of {} refused", target.display_path.rsplit(['/', '\\']).next().unwrap()), FsErrorCode::NotObserved))
            }) as IntentFuture<FsVersion>
        }))
        .unwrap();
    let delete_log = log.clone();
    h.ctx
        .on::<DeleteIntentEvent>(Arc::new(move |_target: FsTarget, _actor: FsActor, next: Next<FsVersion>| {
            let log = delete_log.clone();
            Box::pin(async move {
                tokio::task::yield_now().await;
                log.lock().unwrap().push("delete".into());
                next().await
            }) as IntentFuture<FsVersion>
        }))
        .unwrap();
    // The display path is the platform's resolved path (win32 separators on Windows).
    let entered = || log.lock().unwrap().iter().any(|line| line.starts_with("entered a.txt"));
    let write = h.call(&agent, "write", json!({"file_path": "a.txt", "content": "after\n"}));
    tokio::pin!(write);
    // Bounded by time, not by yields: the write's file work on the blocking pool
    // can outlast any fixed number of yields on a slow runner.
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(20);
    while !entered() {
        assert!(tokio::time::Instant::now() < deadline, "the write-intent listener never ran");
        tokio::select! {
            done = &mut write => panic!("the write finished before its intent listener ran: {}", done.text),
            () = tokio::time::sleep(std::time::Duration::from_millis(1)) => {}
        }
    }
    gate.notify_one();
    assert_eq!(h.read("a.txt"), "before\n", "the write waits for the listener");
    let written = write.await;
    assert!(!written.is_error, "{}", written.text);
    assert_eq!(h.read("a.txt"), "after\n");
    // The chain ends in the caller's own fallback (`() => last`): the editor's
    // create guards with createIfAbsent.
    gate.notify_one();
    let created = h.call(&agent, "str_replace_editor", json!({"command": "create", "path": format!("{}/c.txt", h.cwd()), "file_text": "c"})).await;
    assert!(!created.is_error, "{}", created.text);
    let refused = h.call(&agent, "edit", json!({"file_path": "b.txt", "old_string": "keep", "new_string": "lost"})).await;
    assert!(refused.is_error);
    // The refusal keeps its code (FS_NOT_OBSERVED gets the tool's remediation text).
    let separator = std::path::MAIN_SEPARATOR;
    assert_eq!(refused.text, format!("Error: cannot modify \"{{{{cwd}}}}{separator}b.txt\": file has not been read \u{2014} read the file, then retry"));
    assert_eq!(h.read("b.txt"), "keep\n");
    let patch = "*** Begin Patch\n*** Delete File: gone.txt\n*** End Patch";
    let deleted = h.call(&agent, "apply_patch", json!({"input": patch})).await;
    assert!(!deleted.is_error, "{}", deleted.text);
    assert!(!h.workspace().join("gone.txt").exists());
    let log = log.lock().unwrap().clone();
    assert_eq!(
        log[..5],
        ["entered a.txt None", "captured \"before\\n\"", "entered c.txt Some(CreateIfAbsent)", "captured \"after\\n\"", "edit refused"]
    );
    // Planning and the deletion each ask (planPatch preflight, then the operation).
    assert!(log.len() > 5 && log[5..].iter().all(|line| line == "delete"), "{log:?}");
}

// ------------------------------------------------- structuredPatch hunks (workspace-changes compare.spec.ts)

/// `compareText` of workspace-changes over [`super::diff::structured_patch`].
fn compare_text(before: Option<&str>, after: Option<&str>, timeout_ms: u64) -> (Vec<super::diff::Hunk>, bool) {
    let terminated = |text: &str| if text.is_empty() || text.ends_with('\n') { text.to_owned() } else { format!("{text}\n") };
    let lines = |text: &str| -> Vec<String> {
        if text.is_empty() { Vec::new() } else { text[..text.len() - 1].split('\n').map(str::to_owned).collect() }
    };
    let (old, new) = (terminated(before.unwrap_or("")), terminated(after.unwrap_or("")));
    match super::diff::structured_patch(&old, &new, 3, Some(std::time::Duration::from_millis(timeout_ms))) {
        Some(hunks) => (hunks, false),
        None => {
            let (old_lines, new_lines) = (lines(&old), lines(&new));
            let body = old_lines.iter().map(|line| format!("-{line}")).chain(new_lines.iter().map(|line| format!("+{line}"))).collect();
            let hunk = super::diff::Hunk { old_start: 1, old_lines: old_lines.len(), new_start: 1, new_lines: new_lines.len(), lines: body };
            (vec![hunk], true)
        }
    }
}

#[test]
fn structured_patch_reports_hunk_headers_and_degrades_on_timeout() {
    let headers = |hunks: &[super::diff::Hunk]| -> Vec<[usize; 4]> {
        hunks.iter().map(|hunk| [hunk.old_start, hunk.old_lines, hunk.new_start, hunk.new_lines]).collect()
    };
    let count = |hunks: &[super::diff::Hunk], sign: char| hunks.iter().flat_map(|hunk| &hunk.lines).filter(|line| line.starts_with(sign)).count();
    let before = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"].join("\n");
    let after = ["a", "b", "c", "D", "e", "f", "g", "h", "i", "j", "k"].join("\n");
    let (hunks, coarse) = compare_text(Some(&before), Some(&after), 100);
    assert!(!coarse);
    assert_eq!((count(&hunks, '+'), count(&hunks, '-')), (2, 1));
    assert_eq!(
        hunks,
        vec![super::diff::Hunk {
            old_start: 1,
            old_lines: 10,
            new_start: 1,
            new_lines: 11,
            lines: [" a", " b", " c", "-d", "+D", " e", " f", " g", " h", " i", " j", "+k"].map(str::to_owned).to_vec(),
        }]
    );
    let z = "z\n".repeat(10);
    let (far, _) = compare_text(Some(&format!("{before}\n{z}end")), Some(&format!("{after}\n{z}END")), 100);
    assert_eq!(headers(&far), [[1, 13, 1, 14], [18, 4, 19, 4]]);
    let (created, _) = compare_text(None, Some("x\ny\n"), 100);
    assert_eq!(headers(&created), [[1, 0, 1, 2]]);
    let (removed, _) = compare_text(Some("x\n"), None, 100);
    assert_eq!((count(&removed, '+'), count(&removed, '-')), (0, 1));
    let (appended, _) = compare_text(Some("last"), Some("last\nadded"), 100);
    assert_eq!((count(&appended, '+'), count(&appended, '-')), (1, 0));
    assert_eq!(compare_text(Some("same\n"), Some("same\n"), 100), (Vec::new(), false));
    assert_eq!(compare_text(None, None, 100), (Vec::new(), false));
    // Without a timeout the line lists are those `computeHunkDiffs` reads.
    assert_eq!(super::diff::structured_patch_lines("a\nb\n", "a\nc", 3), vec![vec![" a", "-b", "+c", "\\ No newline at end of file"]]);
    // The timeout degrades to whole-file replacement.
    let old: Vec<String> = (0..4000).map(|i| format!("old {i}")).collect();
    let new: Vec<String> = (0..4000).map(|i| format!("new {i}")).collect();
    let (coarse_hunks, coarse) = compare_text(Some(&old.join("\n")), Some(&new.join("\n")), 1);
    assert!(coarse);
    assert_eq!(headers(&coarse_hunks), [[1, 4000, 1, 4000]]);
    assert_eq!((coarse_hunks[0].lines[0].as_str(), coarse_hunks[0].lines.last().unwrap().as_str()), ("-old 0", "+new 3999"));
    // (The spec's 8000-line creation also degrades at 1 ms in Node; its search is
    // linear, so a native build may finish in time: not asserted here.)
}
