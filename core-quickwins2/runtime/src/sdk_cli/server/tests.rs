//! Ports of packages/sdk/server/tests cases about the server itself
//! (lifecycle, wait, shutdown, protocol, errors). Expected texts are the
//! original's (server.ts, query-content.ts, query-input.ts, index.ts and the
//! spec files named on each test).
use super::*;
use crate::plugin_host::fiber::FiberState;
use crate::plugin_host::loader::Catalog;
use crate::plugin_host::registries::llm::{
    Adapter, BoxStream, ChunkStream, Chunks, GenerateOptions, ModelInfo,
};
use crate::plugin_host::{BoxFuture, Root, RootFacts};
use std::collections::VecDeque;
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

// The worker check area next to this repository (dsh-rust-port-checks is a sibling of dsh-rust-port).
const CHECKS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../dsh-rust-port-checks/core-sdk-server"
);

#[derive(Clone)]
enum Reply {
    Text(&'static str),
    Hang,
    Fail(&'static str),
    /// One call of the named tool.
    Call(&'static str),
}

struct Mock {
    replies: Mutex<VecDeque<Reply>>,
}

struct Hanging;
impl ChunkStream for Hanging {
    fn next(&mut self) -> BoxFuture<'_, Option<Value>> {
        Box::pin(std::future::pending())
    }
}

impl Adapter for Mock {
    fn model_info(&self, _provider: &str, _model: &str) -> Result<ModelInfo, String> {
        Ok(ModelInfo::default())
    }
    fn stream(&self, _options: GenerateOptions) -> BoxStream {
        let reply = self.replies.lock().unwrap().pop_front().unwrap_or(Reply::Text("answer"));
        match reply {
            Reply::Text(text) => Box::new(Chunks(VecDeque::from([
                json!({"type": "block-start", "index": 0, "blockType": "text"}),
                json!({"type": "text-delta", "index": 0, "text": text}),
                json!({"type": "block-end", "index": 0, "block": {"type": "text", "text": text}}),
                json!({"type": "finish", "reason": {"kind": "stop"}}),
            ]))),
            Reply::Hang => Box::new(Hanging),
            Reply::Fail(message) => Box::new(Chunks(VecDeque::from([
                crate::plugin_host::registries::llm::failure_chunk(message, "UNKNOWN", false),
            ]))),
            Reply::Call(name) => Box::new(Chunks(VecDeque::from([
                json!({"type": "block-start", "index": 0, "blockType": "tool-call"}),
                json!({"type": "block-end", "index": 0, "block": {"type": "tool-call", "id": "c1", "name": name, "arguments": "{}"}}),
                json!({"type": "finish", "reason": {"kind": "tool-calls"}}),
            ]))),
        }
    }
}

struct Harness {
    ctx: Context,
    dir: Arc<tempfile::TempDir>,
    server: Arc<SdkServer>,
    frames: Arc<Mutex<Vec<Value>>>,
}

fn temp_dir() -> tempfile::TempDir {
    let base = std::fs::canonicalize(CHECKS)
        .ok()
        .filter(|dir| dir.is_dir())
        .unwrap_or_else(std::env::temp_dir);
    tempfile::Builder::new()
        .prefix("sdk-server-test-")
        .tempdir_in(base)
        .unwrap()
}

fn harness(replies: Vec<Reply>) -> Harness {
    harness_in(Arc::new(temp_dir()), replies)
}

fn harness_in(dir: Arc<tempfile::TempDir>, replies: Vec<Reply>) -> Harness {
    let ctx = Root::new(RootFacts {
        home: dir.path().to_path_buf(),
        cwd: dir.path().to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: "darwin",
        resolve_package: Box::new(|_| None),
    });
    let root = dir.path().join("sessions").to_string_lossy().into_owned();
    let mount = |name: &str, config: Value| {
        let plugin = crate::plugins::NativeCatalog.resolve(&ctx, name).unwrap();
        let fiber = ctx.plugin(plugin, config, Default::default()).unwrap();
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    };
    mount(
        "@deepseek-ai/dsh-session-persistence-jsonl",
        json!({"root": root, "compression": "none"}),
    );
    for name in [
        "@deepseek-ai/dsh-llm",
        "@deepseek-ai/dsh-agent",
        "@deepseek-ai/dsh-agent-loop",
        "@deepseek-ai/dsh-tools",
        "@deepseek-ai/dsh-commands",
    ] {
        mount(name, json!({}));
    }
    let llm = ctx.get::<Llm>("llm").unwrap();
    llm.register_adapter(
        &ctx,
        vec!["mock".into()],
        Arc::new(Mock {
            replies: Mutex::new(replies.into()),
        }),
    )
    .unwrap();
    let frames: Arc<Mutex<Vec<Value>>> = Arc::default();
    let sink_frames = frames.clone();
    let transport = Transport::new(Arc::new(move |line: &str| {
        assert!(line.ends_with('\n'));
        sink_frames
            .lock()
            .unwrap()
            .push(serde_json::from_str(line).unwrap());
    }));
    let server = install(&ctx, &json!({}), transport).unwrap();
    Harness {
        ctx,
        dir,
        server,
        frames,
    }
}

fn params(value: Value) -> Map<String, Value> {
    value.as_object().cloned().unwrap_or_default()
}

impl Harness {
    fn cwd(&self) -> String {
        self.dir.path().to_string_lossy().into_owned()
    }

    async fn call(&self, method: &str, value: Value) -> Result<Value, String> {
        self.server.handle(method, &params(value)).await
    }

    async fn initialize(&self) {
        self.call(
            "initialize",
            json!({"cwd": self.cwd(), "provider": "mock", "model": "mock"}),
        )
        .await
        .unwrap();
    }

    async fn prompt(&self, session: &str, text: &str) -> Result<Value, String> {
        self.call(
            "session/prompt",
            json!({"sessionId": session, "contentBlocks": [{"type": "text", "text": text}]}),
        )
        .await
    }

    fn agent(&self, id: &str) -> Option<Arc<Agent>> {
        self.ctx.get::<Agents>("agents").unwrap().get(id)
    }

    fn frames(&self) -> Vec<Value> {
        self.frames.lock().unwrap().clone()
    }

    fn events(&self, id: &str) -> Vec<Value> {
        let agent = self.agent(id).unwrap();
        agent
            .snapshot_events(0, None)
            .iter()
            .map(|event| (**event).clone())
            .collect()
    }

    /// Serve `lines` over a fresh channel; returns the sender and the serve task.
    fn serve(&self) -> (
        mpsc::UnboundedSender<String>,
        tokio::task::JoinHandle<Result<(), String>>,
    ) {
        let (lines, input) = mpsc::unbounded_channel();
        let task = tokio::spawn(self.server.clone().serve_lines(input));
        (lines, task)
    }

    async fn frame(&self, what: &str, predicate: impl Fn(&Value) -> bool) -> Value {
        for _ in 0..2000 {
            if let Some(frame) = self.frames().into_iter().find(|frame| predicate(frame)) {
                return frame;
            }
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        panic!("no {what} frame; frames: {:#?}", self.frames());
    }
}

fn send(lines: &mpsc::UnboundedSender<String>, frame: Value) {
    lines.send(format!("{frame}\n")).unwrap();
}

async fn bounded<T>(what: &str, future: impl std::future::Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(10), future)
        .await
        .unwrap_or_else(|_| panic!("{what} did not finish (deadlock)"))
}

// ---- protocol (packages/sdk/protocol/src/transport.ts) ----

#[test]
fn only_identified_method_frames_are_requests() {
    let (id, method, params) =
        request_frame(r#"  {"jsonrpc":"2.0","id":7,"method":"initialize","params":[1]}  "#).unwrap();
    assert_eq!((id, method.as_str(), params), (json!(7), "initialize", Map::new()));
    let (id, _, params) =
        request_frame(r#"{"id":"a","method":"m","params":{"x":1}}"#).unwrap();
    assert_eq!((id, params), (json!("a"), params_of(json!({"x": 1}))));
    // Notifications, responses, null or object ids, malformed and blank lines.
    for line in [
        r#"{"jsonrpc":"2.0","method":"shutdown"}"#,
        r#"{"jsonrpc":"2.0","id":1,"result":{}}"#,
        r#"{"id":null,"method":"shutdown"}"#,
        r#"{"id":{},"method":"shutdown"}"#,
        r#"{"id":1,"method":5}"#,
        "not json",
        "[1,2]",
        "   ",
    ] {
        assert!(request_frame(line).is_none(), "{line}");
    }
}

fn params_of(value: Value) -> Map<String, Value> {
    params(value)
}

#[tokio::test]
async fn rejects_unknown_runtime_methods() {
    // server.spec.ts "rejects unknown JSON-RPC runtime methods"
    let h = harness(vec![]);
    assert_eq!(
        h.call("does/not/exist", json!({})).await.unwrap_err(),
        "unknown DeepSeek Harness SDK runtime method: does/not/exist"
    );
}

#[tokio::test]
async fn handler_failures_become_internal_error_frames() {
    let h = harness(vec![]);
    let (lines, task) = h.serve();
    send(&lines, json!({"jsonrpc": "2.0", "id": 1, "method": "session/wait", "params": {"sessionId": "x"}}));
    send(&lines, json!({"jsonrpc": "2.0", "method": "shutdown"}));
    let frame = h.frame("error", |frame| frame["id"] == 1).await;
    assert_eq!(
        frame,
        json!({"jsonrpc": "2.0", "id": 1, "error": {"code": -32603, "message": "SDK server is not initialized"}})
    );
    drop(lines);
    bounded("serve", task).await.unwrap().unwrap();
    // The notification-shaped `shutdown` was not executed as a request.
    assert_eq!(h.frames().len(), 1);
}

// ---- configuration (index.ts Config) ----

#[test]
fn config_defaults_and_bounds() {
    assert_eq!(Options::parse(&json!({})).unwrap(), Options::default());
    assert_eq!(
        Options::parse(&json!({"maxTokensAsSuccess": true, "startupWaitMs": 5000})).unwrap(),
        Options {
            max_tokens_as_success: true,
            startup_wait_ms: 5000
        }
    );
    assert!(Options::parse(&json!({"startupWaitMs": -1})).is_err());
    assert!(Options::parse(&json!({"startupWaitMs": 1.5})).is_err());
    assert!(Options::parse(&json!({"startupWaitMs": 2_147_483_648u64})).is_err());
    assert!(Options::parse(&json!({"maxTokensAsSuccess": "yes"})).is_err());
}

#[tokio::test]
async fn publishes_session_activation_readiness() {
    let h = harness(vec![]);
    assert!(h.ctx.has("sdkSessionActivation"));
    assert!(h.ctx.has("sdkServer"));
}

// ---- initialize (server.spec.ts) ----

#[tokio::test]
async fn initialize_rejects_malformed_values_at_the_wire_boundary() {
    let h = harness(vec![]);
    let cwd = h.cwd();
    for max in [json!(0), json!(-1), json!(1.5), json!(9_007_199_254_740_992u64), json!("1")] {
        assert_eq!(
            h.call("initialize", json!({"cwd": cwd, "provider": "mock", "model": "m", "maxTokens": max}))
                .await
                .unwrap_err(),
            "initialize maxTokens must be a positive safe integer",
            "{max}"
        );
    }
    for effort in [json!(""), json!(5)] {
        assert_eq!(
            h.call("initialize", json!({"cwd": cwd, "provider": "mock", "model": "m", "reasoningEffort": effort}))
                .await
                .unwrap_err(),
            "initialize reasoningEffort must be a non-empty string"
        );
    }
    assert_eq!(
        h.call("initialize", json!({"cwd": cwd, "provider": "mock", "model": "m", "approvalRequests": "yes"}))
            .await
            .unwrap_err(),
        "initialize approvalRequests must be a boolean"
    );
    assert_eq!(
        h.call("initialize", json!({"cwd": cwd, "provider": "missing", "model": "m"}))
            .await
            .unwrap_err(),
        "no adapter registered for provider \"missing\""
    );
    assert_eq!(
        h.call("initialize", json!({"cwd": cwd, "model": "m"})).await.unwrap_err(),
        "no adapter registered for provider \"undefined\""
    );
    assert_eq!(
        h.call("initialize", json!({"provider": "mock", "model": "m"})).await.unwrap_err(),
        "The \"paths[0]\" argument must be of type string. Received undefined"
    );
    // Nothing was configured by the rejected handshakes.
    assert_eq!(h.prompt("s", "hi").await.unwrap_err(), "SDK server is not initialized");
    let reply = h
        .call("initialize", json!({"cwd": cwd, "provider": "mock", "model": "m"}))
        .await
        .unwrap();
    assert_eq!(
        reply,
        json!({"serverInfo": {"name": "deepseek-harness-sdk-runtime", "version": "0.0.1"}})
    );
}

#[test]
fn resolves_relative_paths_lexically() {
    let cwd = std::env::current_dir().unwrap().to_string_lossy().into_owned();
    assert_eq!(resolve_path("."), cwd);
    #[cfg(unix)]
    {
        assert_eq!(resolve_path("/a/b/../c/./d/"), "/a/c/d");
        assert_eq!(resolve_path("/.."), "/");
    }
    // `path.win32.resolve`: drive-qualified, either separator, `..` stops at the root.
    #[cfg(windows)]
    {
        assert_eq!(resolve_path(r"C:\a\b\..\c/./d\"), r"C:\a\c\d");
        assert_eq!(resolve_path(r"C:\.."), r"C:\");
    }
}

#[tokio::test]
async fn requests_before_initialize_are_rejected() {
    let h = harness(vec![]);
    for (method, value) in [
        ("session/prompt", json!({"sessionId": "s", "contentBlocks": []})),
        ("session/query", json!({"sessionId": "s", "contentBlocks": [{"type": "text", "text": "hi"}]})),
        ("session/resume", json!({"sessionId": "s"})),
        ("session/wait", json!({"sessionId": "s"})),
        ("session/working-directory/get", json!({"sessionId": "s"})),
    ] {
        assert_eq!(h.call(method, value).await.unwrap_err(), NOT_INITIALIZED, "{method}");
    }
}

// ---- request validation (server.ts handleRequest) ----

#[tokio::test]
async fn validates_request_parameters() {
    let h = harness(vec![]);
    h.initialize().await;
    let cases = [
        ("session/prompt", json!({"sessionId": "s", "contentBlocks": [], "timeZone": 5}), "session/prompt timeZone must be a string"),
        ("session/prompt", json!({"sessionId": "s", "contentBlocks": [], "timeZone": null}), "session/prompt timeZone must be a string"),
        ("session/query", json!({"contentBlocks": []}), "session/query requires a non-empty sessionId and contentBlocks, with an optional timeZone"),
        ("session/query", json!({"sessionId": "s", "contentBlocks": [], "extra": 1}), "session/query requires a non-empty sessionId and contentBlocks, with an optional timeZone"),
        ("session/query", json!({"sessionId": "s", "contentBlocks": [{"type": "text", "text": "x"}], "timeZone": 1}), "session/query timeZone must be a string"),
        ("session/resume", json!({"sessionId": ""}), "session/resume requires a non-empty sessionId string"),
        ("session/resume", json!({"sessionId": "s", "cwd": "/"}), "unknown session/resume parameter \"cwd\"; expected sessionId and optional permissionMode"),
        ("session/resume", json!({"sessionId": "s", "permissionMode": ""}), "session/resume permissionMode must be a non-empty string"),
        ("session/resume", json!({"sessionId": "s", "permissionMode": "read-only"}), "session/resume permissionMode requires the permission-presets service"),
        ("session/wait", json!({"sessionId": 1}), "session/wait requires a sessionId string"),
        ("session/wait", json!({"sessionId": "nope"}), "unknown SDK session: nope"),
        ("session/working-directory/get", json!({"sessionId": ""}), "working-directory requests require a non-empty sessionId"),
        ("session/working-directory/set", json!({"sessionId": "s"}), "working-directory set requires a path string"),
    ];
    for (method, value, expected) in cases {
        assert_eq!(h.call(method, value.clone()).await.unwrap_err(), expected, "{method} {value}");
    }
    // A rejected permissionMode leaves no open session behind.
    assert!(h.agent("s").is_none());
}

// ---- query content and recognition (query-content.ts, query-input.spec.ts) ----

#[test]
fn query_content_validation() {
    let cases = [
        (json!([]), "session/query requires a non-empty contentBlocks array"),
        (json!("x"), "session/query requires a non-empty contentBlocks array"),
        (json!([5]), "SDK content blocks require a string type"),
        (json!([{"text": "x"}]), "SDK content blocks require a string type"),
        (json!([{"type": "text", "text": 1}]), "SDK text blocks require only type and string text"),
        (json!([{"type": "text", "text": "x", "extra": 1}]), "SDK text blocks require only type and string text"),
        (json!([{"type": "image", "data": "x", "mimeType": "image/bmp"}]), "SDK encoded images require string data, a supported mimeType and an optional string name"),
        (json!([{"type": "image", "data": "x", "mimeType": "image/png", "name": 1}]), "SDK encoded images require string data, a supported mimeType and an optional string name"),
        (json!([{"type": "image"}]), "SDK image blocks require encoded data or a durable attachment reference"),
        (json!([{"type": "image", "attachment": []}]), "SDK image blocks require encoded data or a durable attachment reference"),
        (json!([{"type": "text", "text": " \n\t"}]), "session/query requires non-blank text or non-text content"),
    ];
    for (value, expected) in cases {
        assert_eq!(query::query_content(Some(&value)).unwrap_err(), expected, "{value}");
    }
    assert_eq!(
        query::query_content(Some(&json!([{"name": "a", "mimeType": "image/png", "data": "d", "type": "image"}]))).unwrap(),
        vec![json!({"type": "image", "data": "d", "mimeType": "image/png", "name": "a"})]
    );
    assert!(query::query_content(Some(&json!([{"type": "custom", "x": 1}]))).is_ok());
}

fn descriptors() -> Vec<Value> {
    vec![
        json!({"name": "compact", "description": "c", "definitionId": "@deepseek-ai/dsh-command-compact"}),
        json!({"name": "export", "description": "e", "definitionId": "@deepseek-ai/dsh-session-log-export"}),
        json!({"name": "feedback", "description": "f", "definitionId": "@deepseek-ai/dsh-command-feedback"}),
        json!({"name": "goal", "description": "g", "definitionId": "@deepseek-ai/dsh-command-goal"}),
        json!({"name": "permission", "description": "p", "definitionId": "@deepseek-ai/dsh-permission-presets"}),
        json!({"name": "plan", "description": "p", "definitionId": "@deepseek-ai/dsh-plan-mode"}),
        json!({"name": "model", "description": "m"}),
        json!({"name": "file", "description": "f"}),
    ]
}

#[test]
fn query_command_recognizes_desktop_forms() {
    let commands = descriptors();
    let cases = [
        ("/compact", "/compact"), (" \n/compact \t", "/compact"), ("/压缩", "/compact"),
        ("/permission workspace-write", "/permission workspace-write"),
        (" \n/权限\tread-only \t", "/permission\tread-only"),
        ("/permission\ncustom-deployment-preset", "/permission\ncustom-deployment-preset"),
        ("/permission\rread-only", "/permission\rread-only"),
        ("/permission  missing extra", "/permission  missing extra"),
        ("/plan", "/plan"), ("/计划", "/plan"), (" \n/plan off\t ", "/plan off"),
        ("/计划\nDesign the change", "/plan\nDesign the change"),
        ("/plan  off extra", "/plan  off extra"),
        ("/goal", "/goal"), ("/目标", "/goal"), ("/目标\nfinish the task", "/goal\nfinish the task"),
        ("/goal edit new objective", "/goal edit new objective"), ("/goal pause", "/goal pause"),
        ("/goal resume", "/goal resume"), ("/goal clear", "/goal clear"),
        ("/plan\u{3000}Inspect\u{3000}the\nchange", "/plan Inspect\u{3000}the\nchange"),
        ("/计划\u{a0}\t设计\u{a0}方案", "/plan \t设计\u{a0}方案"),
        ("/goal\u{2003}Finish\u{3000}the task", "/goal Finish\u{3000}the task"),
        ("/目标\u{3000}\u{a0}完成任务", "/goal \u{a0}完成任务"),
        ("/permission\u{a0}read-only", "/permission read-only"),
        ("/权限\u{202f}\tread-only", "/permission \tread-only"),
    ];
    for (text, expected) in cases {
        assert_eq!(query::query_command(text, &commands).as_deref(), Some(expected), "{text:?}");
    }
    for text in [
        "ordinary text", "/", "/unknown", "/usr/bin", "/COMPACT", "/模型", "/文件",
        "/compact extra", "/压缩 extra", "/export path", "/model extra", "/file path",
        "/plans inspect", "/goals finish", "/反馈 problem",
        "/permission", " \n/permission \t", "/权限", "/权限\n\t", "/permissions read-only",
        "/导出", "/export", "/model", "/file",
    ] {
        assert_eq!(query::query_command(text, &commands), None, "{text:?}");
    }
    let replaced = [json!({"name": "compact", "description": "s"}), json!({"name": "permission", "description": "s"})];
    assert_eq!(query::query_command("/compact", &replaced), None);
    assert_eq!(query::query_command("/压缩", &replaced), None);
    assert_eq!(query::query_command("/权限 read-only", &replaced), None);
}

#[test]
fn command_images_require_one_text_block() {
    let blocks = vec![
        json!({"type": "text", "text": "/plan"}),
        json!({"type": "image", "data": "d", "mimeType": "image/png"}),
    ];
    assert_eq!(query::query_command_images(&blocks, 0).unwrap(), vec![blocks[1].clone()]);
    let two = vec![json!({"type": "text", "text": "/plan"}), json!({"type": "text", "text": "x"})];
    assert_eq!(
        query::query_command_images(&two, 0).unwrap_err(),
        "Native SDK commands require one text block and optional encoded image blocks"
    );
}

// ---- prompt time zone (time-zone.spec.ts) ----

#[tokio::test]
async fn prompt_time_zones() {
    let h = harness(vec![]);
    h.initialize().await;
    for zone in ["", " UTC", "CST", "+08:00", "Not/A_Real_Zone"] {
        let error = h
            .call("session/prompt", json!({"sessionId": "tz", "contentBlocks": [{"type": "text", "text": "x"}], "timeZone": zone}))
            .await
            .unwrap_err();
        assert_eq!(
            error,
            format!("timeZone must be UTC or a valid IANA Area/Location name: {}", Value::String(zone.into()))
        );
    }
    // Rejected before Session creation.
    assert!(h.agent("tz").is_none());
    h.call("session/prompt", json!({"sessionId": "tz", "contentBlocks": [{"type": "text", "text": "x"}], "timeZone": "Asia/Seoul"}))
        .await
        .unwrap();
    let agent = h.agent("tz").unwrap();
    agent.when_idle().await;
    let user = h
        .events("tz")
        .into_iter()
        .find(|event| event["type"] == "user/message")
        .unwrap();
    assert_eq!(user["data"]["source"], json!({"kind": "user", "clientTimeZone": "Asia/Seoul"}));
    assert_eq!(
        user["data"].as_object().unwrap().keys().collect::<Vec<_>>(),
        ["content", "source", "role", "id"]
    );
}

#[test]
fn sampled_zone_is_canonicalized_or_dropped() {
    assert_eq!(prompt_time_zone(Some("UTC")).unwrap().as_deref(), Some("UTC"));
    assert!(prompt_time_zone(Some("Etc/Unknown")).is_err());
}

// ---- wait (wait.spec.ts, server.spec.ts) ----

#[tokio::test]
async fn wait_answers_after_the_idle_notification() {
    let h = harness(vec![]);
    let (lines, task) = h.serve();
    send(&lines, json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"cwd": h.cwd(), "provider": "mock", "model": "mock"}}));
    h.frame("initialize", |f| f["id"] == 1).await;
    send(&lines, json!({"jsonrpc": "2.0", "id": 2, "method": "session/prompt", "params": {"sessionId": "main", "contentBlocks": [{"type": "text", "text": "hi"}]}}));
    h.frame("prompt", |f| f["id"] == 2).await;
    send(&lines, json!({"jsonrpc": "2.0", "id": 3, "method": "session/wait", "params": {"sessionId": "main"}}));
    let reply = h.frame("wait", |f| f["id"] == 3).await;
    assert_eq!(reply["result"], json!({}));
    let frames = h.frames();
    let wait_at = frames.iter().position(|f| f["id"] == 3).unwrap();
    let idle_at = frames
        .iter()
        .position(|f| f["method"] == "session.status" && f["params"]["status"] == "idle")
        .unwrap();
    let turn_end_at = frames
        .iter()
        .position(|f| f["method"] == "session.event" && f["params"]["event"]["type"] == "turn/end")
        .unwrap();
    assert!(turn_end_at < wait_at && idle_at < wait_at, "{frames:#?}");
    drop(lines);
    bounded("serve", task).await.unwrap().unwrap();
}

#[tokio::test]
async fn wait_rejects_a_live_failure_without_a_later_terminal_and_recovers() {
    // wait.spec.ts "retains an error emitted during terminal publication"
    let h = harness(vec![]);
    h.initialize().await;
    h.prompt("main", "first").await.unwrap();
    let agent = h.agent("main").unwrap();
    agent.when_idle().await;
    let handle: AgentRef = agent.clone();
    for listener in h.ctx.listeners::<AgentError>() {
        listener(&handle, 1, 0, "terminal publication failed");
    }
    assert_eq!(
        h.call("session/wait", json!({"sessionId": "main"})).await.unwrap_err(),
        "terminal publication failed"
    );
    h.prompt("main", "recover").await.unwrap();
    assert_eq!(h.call("session/wait", json!({"sessionId": "main"})).await.unwrap(), json!({}));
}

#[tokio::test]
async fn wait_leaves_a_represented_turn_error_in_the_durable_outcome() {
    // wait.spec.ts "leaves a represented turn error in the durable outcome"
    let h = harness(vec![Reply::Fail("represented failure")]);
    h.initialize().await;
    h.prompt("main", "fail normally").await.unwrap();
    assert_eq!(h.call("session/wait", json!({"sessionId": "main"})).await.unwrap(), json!({}));
    let end = h
        .events("main")
        .into_iter()
        .rev()
        .find(|event| event["type"] == "turn/end")
        .unwrap();
    assert_eq!(end["data"]["reason"]["kind"], "error", "{end}");
}

#[tokio::test]
async fn rejects_a_prompt_for_an_agent_disposed_outside_the_server() {
    // server.spec.ts "rejects a prompt for a session whose agent was disposed outside the server"
    // and "reports when the registry dropped the agent if no plugin unload accompanied it".
    let h = harness(vec![]);
    h.initialize().await;
    h.prompt("dropped", "while live").await.unwrap();
    h.agent("dropped").unwrap().when_idle().await;
    h.ctx.get::<Agents>("agents").unwrap().dispose_all().await.unwrap();
    let error = h.prompt("dropped", "after detach").await.unwrap_err();
    assert!(
        error.starts_with("session agent was disposed outside the server: dropped; the agent loop was unloaded at ")
            && error.ends_with("Z while the runtime keeps running"),
        "{error}"
    );
    let wait = h.call("session/wait", json!({"sessionId": "dropped"})).await.unwrap_err();
    assert!(wait.starts_with("session agent was disposed outside the server: dropped;"), "{wait}");
}

#[tokio::test]
#[ignore = "needs the fake registry order: server.spec fakes agents.get dropping the agent before whenIdle resolves; the real loop detaches after idle, and the real-host variant needs a running child (subagents service)"]
async fn reports_its_own_shutdown_to_a_wait_that_outlives_the_agent() {
    // server.spec.ts "reports its own shutdown to a wait that outlives the agent"
    let h = harness(vec![Reply::Hang]);
    h.initialize().await;
    h.prompt("closing", "hi").await.unwrap();
    let server = h.server.clone();
    let waiting = tokio::spawn(async move {
        server.handle("session/wait", &params(json!({"sessionId": "closing"}))).await
    });
    tokio::task::yield_now().await;
    assert_eq!(bounded("shutdown", h.server.shutdown()).await.unwrap(), json!({}));
    assert_eq!(
        bounded("wait", waiting).await.unwrap().unwrap_err(),
        "session agent was disposed outside the server: closing; the SDK server is shutting down"
    );
    assert_eq!(h.prompt("closing", "late").await.unwrap_err(), "SDK server is shutting down");
}

// ---- lifetime (plugin-apply.spec.ts, shutdown.spec.ts; spine1 review blocker) ----

fn iso_suffix(text: &str, prefix: &str) -> bool {
    let Some(rest) = text.strip_prefix(prefix) else {
        return false;
    };
    let re = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$").unwrap();
    re.is_match(rest)
}

#[tokio::test]
async fn end_of_input_with_a_wait_in_flight_does_not_deadlock() {
    // Codex sdk2 ran the pinned plugin (AgentLoop, AgentRegistry, in-memory
    // stdio, hanging model, no subagents): EOF then root disposal answers the
    // pending wait with the disposal error. Root disposal moves the `agents`
    // provider out of ACTIVE, and Cordis `ctx.get` (reflect.ts _getImpl,
    // strict) then returns undefined while the registry still stores the
    // agent, so the wait's second `assertLiveAgent` fails.
    let h = harness(vec![Reply::Hang]);
    let (lines, task) = h.serve();
    send(&lines, json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"cwd": h.cwd(), "provider": "mock", "model": "mock"}}));
    h.frame("initialize", |f| f["id"] == 1).await;
    send(&lines, json!({"jsonrpc": "2.0", "id": 2, "method": "session/prompt", "params": {"sessionId": "main", "contentBlocks": [{"type": "text", "text": "hang"}]}}));
    h.frame("prompt", |f| f["id"] == 2).await;
    send(&lines, json!({"jsonrpc": "2.0", "id": 3, "method": "session/wait", "params": {"sessionId": "main"}}));
    tokio::time::sleep(Duration::from_millis(20)).await;
    drop(lines);
    bounded("serve after EOF", task).await.unwrap().unwrap();
    let agents = h.ctx.get::<Agents>("agents").unwrap();
    // The launcher (sdk_cli.rs) disposes the root after `serve` returns.
    bounded("root disposal", h.ctx.dispose_all()).await;
    // Root disposal withdrew the registry service itself.
    assert!(h.ctx.get::<Agents>("agents").is_none());
    let reply = h.frame("wait", |f| f["id"] == 3).await;
    assert_eq!(reply["error"]["code"], -32603, "{reply}");
    let message = reply["error"]["message"].as_str().unwrap_or_default();
    assert!(
        iso_suffix(
            message,
            "session agent was disposed outside the server: main; the runtime is shutting down; last process event before teardown: stdin closed at "
        ),
        "{reply}"
    );
    assert!(agents.get("main").is_none());
    assert!(!h
        .frames()
        .iter()
        .any(|f| f["method"] == "session.status" && f["params"]["status"] == "idle"));
}

#[tokio::test]
async fn an_sdk_shutdown_answers_a_pending_wait_and_itself_with_empty_results() {
    // Codex sdk2, same setup as the EOF case but an SDK `shutdown` request:
    // the registry provider stays ACTIVE, the wait wakes on the disposal
    // idle before `detachAgent()`, and both answer `{}`.
    let h = harness(vec![Reply::Hang]);
    let (lines, task) = h.serve();
    send(&lines, json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"cwd": h.cwd(), "provider": "mock", "model": "mock"}}));
    h.frame("initialize", |f| f["id"] == 1).await;
    send(&lines, json!({"jsonrpc": "2.0", "id": 2, "method": "session/prompt", "params": {"sessionId": "main", "contentBlocks": [{"type": "text", "text": "hang"}]}}));
    h.frame("prompt", |f| f["id"] == 2).await;
    send(&lines, json!({"jsonrpc": "2.0", "id": 3, "method": "session/wait", "params": {"sessionId": "main"}}));
    tokio::time::sleep(Duration::from_millis(20)).await;
    send(&lines, json!({"jsonrpc": "2.0", "id": 4, "method": "shutdown"}));
    bounded("serve after shutdown", task).await.unwrap().unwrap();
    let frames = h.frames();
    let wait = frames.iter().find(|f| f["id"] == 3).unwrap_or_else(|| panic!("{frames:#?}"));
    let shutdown = frames.iter().find(|f| f["id"] == 4).unwrap_or_else(|| panic!("{frames:#?}"));
    assert_eq!((&wait["result"], &shutdown["result"]), (&json!({}), &json!({})), "{frames:#?}");
    assert!(h.agent("main").is_none());
}

#[tokio::test]
async fn racing_shutdowns_in_one_write_to_an_empty_server_both_answer() {
    // plugin-apply.spec.ts "answers shutdown before exiting 0 exactly once,
    // even against a racing second shutdown": an empty server, one write
    // carrying both frames, through the stdin reader.
    let h = harness(vec![]);
    let (reader, mut writer) = std::io::pipe().unwrap();
    {
        use std::io::Write;
        let first = json!({"jsonrpc": "2.0", "id": "sd-1", "method": "shutdown"});
        let second = json!({"jsonrpc": "2.0", "id": "sd-2", "method": "shutdown"});
        writer.write_all(format!("{first}\n{second}\n").as_bytes()).unwrap();
    }
    bounded("serve after shutdown", h.server.clone().serve_reader(reader)).await.unwrap();
    // Both replies were written before serving returned, i.e. before the
    // launcher disposes the root and exits.
    let frames = h.frames();
    let ids: Vec<&Value> = frames.iter().map(|f| &f["id"]).collect();
    assert_eq!(ids, [&json!("sd-1"), &json!("sd-2")], "{frames:#?}");
    assert!(frames.iter().all(|f| f["result"] == json!({})), "{frames:#?}");
    bounded("root disposal", h.ctx.dispose_all()).await;
    // Input after exit is not served.
    {
        use std::io::Write;
        let after = json!({"jsonrpc": "2.0", "id": "after-exit", "method": "initialize", "params": {}});
        let _ = writer.write_all(format!("{after}\n").as_bytes());
    }
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(h.frames().len(), 2);
}

#[tokio::test]
async fn racing_shutdowns_share_one_teardown_and_end_serving() {
    // plugin-apply.spec.ts "answers shutdown before exiting 0 exactly once, even against a racing second shutdown"
    let h = harness(vec![Reply::Hang]);
    let (lines, task) = h.serve();
    send(&lines, json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"cwd": h.cwd(), "provider": "mock", "model": "mock"}}));
    send(&lines, json!({"jsonrpc": "2.0", "id": 2, "method": "session/prompt", "params": {"sessionId": "main", "contentBlocks": [{"type": "text", "text": "hang"}]}}));
    h.frame("prompt", |f| f["id"] == 2).await;
    lines
        .send(format!(
            "{}\n{}\n",
            json!({"jsonrpc": "2.0", "id": "sd-1", "method": "shutdown"}),
            json!({"jsonrpc": "2.0", "id": "sd-2", "method": "shutdown"})
        ))
        .unwrap();
    // One chunk with two frames: the line reader splits it.
    bounded("serve after shutdown", task).await.unwrap().unwrap();
    // Both admitted replies were written before serving returned (the
    // launcher disposes the root only after that).
    let frames = h.frames();
    let first = frames.iter().position(|f| f["id"] == "sd-1");
    let second = frames.iter().position(|f| f["id"] == "sd-2");
    assert!(first.is_some() && second.is_some(), "{frames:#?}");
    let answered = first.into_iter().chain(second).min().unwrap();
    for frame in &frames[answered..] {
        assert!(frame.get("id").is_some(), "notification after the shutdown answer: {frame}");
        assert_eq!(frame["result"], json!({}), "{frame}");
    }
    // Teardown removed the listeners before disposing the hanging agent:
    // its disposal-caused idle status is never notified.
    assert!(
        !frames.iter().any(|f| f["method"] == "session.status" && f["params"]["status"] == "idle"),
        "{frames:#?}"
    );
    // Input after the answer is not served.
    let _ = lines.send(format!("{}\n", json!({"jsonrpc": "2.0", "id": "after-exit", "method": "initialize", "params": {}})));
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert!(h.frames().iter().all(|f| f["id"] != "after-exit"));
    assert!(h.agent("main").is_none());
}

#[tokio::test]
async fn concurrent_shutdown_callers_get_the_same_result() {
    let h = harness(vec![Reply::Hang]);
    h.initialize().await;
    h.prompt("main", "hang").await.unwrap();
    let (a, b) = tokio::join!(h.server.shutdown(), h.server.shutdown());
    assert_eq!((a.unwrap(), b.unwrap()), (json!({}), json!({})));
    assert_eq!(
        h.call("session/query", json!({"sessionId": "x", "contentBlocks": [{"type": "text", "text": "hi"}]}))
            .await
            .unwrap_err(),
        "SDK server is shutting down"
    );
    assert_eq!(h.call("session/resume", json!({"sessionId": "x"})).await.unwrap_err(), "SDK server is shutting down");
}

#[tokio::test]
async fn coalesces_concurrent_session_creation() {
    // server.spec.ts "coalesces concurrent session creation and retries a failed creation"
    let h = harness(vec![]);
    h.initialize().await;
    // Hold creation pending in an agent/created listener so the second call
    // overlaps the first rather than finding a finished record.
    let created = Arc::new(AtomicUsize::new(0));
    let (open, gate) = watch::channel(false);
    let count = created.clone();
    let _listener = h
        .ctx
        .on::<crate::plugin_host::registries::agents::AgentCreated>(Arc::new(move |_agent: AgentRef| {
            count.fetch_add(1, Ordering::SeqCst);
            let mut gate = gate.clone();
            Box::pin(async move {
                let _ = gate.wait_for(|open| *open).await;
                Ok(())
            }) as BoxFuture<'static, Result<(), String>>
        }))
        .unwrap();
    let release = async {
        while created.load(Ordering::SeqCst) == 0 {
            tokio::task::yield_now().await;
        }
        for _ in 0..16 {
            tokio::task::yield_now().await;
        }
        open.send_replace(true);
    };
    let (a, b, ()) = tokio::join!(h.server.get_or_create("shared"), h.server.get_or_create("shared"), release);
    assert!(Arc::ptr_eq(&a.unwrap(), &b.unwrap()));
    assert_eq!(created.load(Ordering::SeqCst), 1);
    h.server.shutdown().await.unwrap();
    assert_eq!(
        h.server.get_or_create("after-shutdown").await.err().unwrap(),
        "SDK server is shutting down"
    );
}

#[tokio::test]
async fn resume_rejects_an_open_session() {
    let h = harness(vec![]);
    h.initialize().await;
    h.prompt("open", "hi").await.unwrap();
    assert_eq!(
        h.call("session/resume", json!({"sessionId": "open"})).await.unwrap_err(),
        "SDK session is already open or opening: open"
    );
}

#[tokio::test]
async fn forwards_whole_agent_status() {
    // server.spec.ts "forwards whole-agent status without attributing a turn outcome"
    let h = harness(vec![]);
    h.initialize().await;
    h.prompt("status", "hi").await.unwrap();
    h.agent("status").unwrap().when_idle().await;
    let statuses: Vec<Value> = h
        .frames()
        .into_iter()
        .filter(|f| f["method"] == "session.status")
        .collect();
    assert_eq!(
        statuses,
        vec![
            json!({"jsonrpc": "2.0", "method": "session.status", "params": {"sessionId": "status", "status": "running"}}),
            json!({"jsonrpc": "2.0", "method": "session.status", "params": {"sessionId": "status", "status": "idle"}}),
        ]
    );
}

#[tokio::test]
async fn working_directory_get_creates_the_session() {
    let h = harness(vec![]);
    h.initialize().await;
    // The test harness composes no workingDirectory service.
    assert_eq!(
        h.call("session/working-directory/get", json!({"sessionId": "wd"})).await.unwrap_err(),
        "the workingDirectory service is unavailable"
    );
    // No fs service: the header keeps the lexically resolved directory.
    let agent = h.agent("wd").unwrap();
    assert_eq!(agent.cwd(), h.cwd());
}

/// A provider recording which operation the server called.
struct FakeDirectories {
    calls: Mutex<Vec<String>>,
}

impl crate::plugin_host::registries::working_directory::WorkingDirectoryRead for FakeDirectories {
    fn get(&self, _agent: &dyn AgentHandle) -> String {
        self.calls.lock().unwrap().push("get".into());
        "/get".into()
    }
    fn ensure<'a>(&'a self, agent: &'a AgentRef, _signal: Option<Signal>) -> BoxFuture<'a, Result<String, String>> {
        self.calls.lock().unwrap().push(format!("ensure {}", agent.id()));
        Box::pin(async { Ok("/ensured".into()) })
    }
    fn set<'a>(&'a self, agent: &'a AgentRef, path: &'a str, _signal: Option<Signal>) -> BoxFuture<'a, Result<String, String>> {
        self.calls.lock().unwrap().push(format!("set {} {path}", agent.id()));
        Box::pin(async move {
            if path == "missing" {
                Err("ENOENT: missing".to_owned())
            } else {
                Ok(format!("/set/{path}"))
            }
        })
    }
}

#[tokio::test]
async fn working_directory_requests_delegate_to_the_composed_provider() {
    // server.ts getWorkingDirectory / setWorkingDirectory.
    let h = harness(vec![]);
    let provider = Arc::new(FakeDirectories { calls: Mutex::default() });
    crate::plugin_host::registries::working_directory::provide(&h.ctx, provider.clone() as WorkingDirectoryService, None).unwrap();
    h.initialize().await;
    assert_eq!(
        h.call("session/working-directory/get", json!({"sessionId": "wd"})).await.unwrap(),
        json!({"cwd": "/ensured"})
    );
    assert_eq!(
        h.call("session/working-directory/set", json!({"sessionId": "wd", "path": "sub"})).await.unwrap(),
        json!({"cwd": "/set/sub"})
    );
    assert_eq!(
        h.call("session/working-directory/set", json!({"sessionId": "wd", "path": "missing"})).await.unwrap_err(),
        "ENOENT: missing"
    );
    assert_eq!(
        *provider.calls.lock().unwrap(),
        ["ensure wd", "set wd sub", "set wd missing"]
    );
}

// ---- sdk1 review: transport admission and unload ----

#[tokio::test]
async fn requests_buffered_before_end_of_input_are_dispatched_before_teardown() {
    // transport.ts drainLines: each complete line starts its handler as it is
    // drained. Initialize first suspends on the loader settlement (index.ts),
    // so the prompt drained in the same chunk runs before it completes and is
    // refused; Codex sdk2 observed exactly this on the pinned plugin.
    let h = harness(vec![Reply::Hang]);
    let (lines, task) = h.serve();
    lines
        .send(format!(
            "{}\n{}\n",
            json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"cwd": h.cwd(), "provider": "mock", "model": "mock"}}),
            json!({"jsonrpc": "2.0", "id": 2, "method": "session/prompt", "params": {"sessionId": "main", "contentBlocks": [{"type": "text", "text": "hi"}]}}),
        ))
        .unwrap();
    drop(lines);
    bounded("serve after EOF", task).await.unwrap().unwrap();
    let agents = h.ctx.get::<Agents>("agents").unwrap();
    bounded("root disposal", h.ctx.dispose_all()).await;
    let frames = h.frames();
    assert_eq!(frames.iter().find(|f| f["id"] == 1).unwrap()["result"]["serverInfo"]["name"], "deepseek-harness-sdk-runtime");
    let prompt = frames.iter().find(|f| f["id"] == 2).unwrap_or_else(|| panic!("{frames:#?}"));
    assert_eq!(prompt["error"], json!({"code": -32603, "message": "SDK server is not initialized"}), "{prompt}");
    assert!(agents.list().is_empty());
}

#[tokio::test]
async fn an_unterminated_final_frame_is_not_dispatched() {
    // transport.ts onInputEnd drains complete lines only.
    let h = harness(vec![]);
    let (lines, task) = h.serve();
    lines.send(format!("{}\n", json!({"jsonrpc": "2.0", "id": "a", "method": "nope"}))).unwrap();
    lines.send(json!({"jsonrpc": "2.0", "id": "b", "method": "nope"}).to_string()).unwrap();
    drop(lines);
    bounded("serve after EOF", task).await.unwrap().unwrap();
    let ids: Vec<Value> = h.frames().iter().map(|f| f["id"].clone()).collect();
    assert_eq!(ids, [json!("a")]);
}

#[test]
fn frames_trim_like_javascript() {
    // A leading BOM is JavaScript whitespace; U+0085 is not.
    assert!(request_frame("\u{feff}{\"id\":1,\"method\":\"m\"}").is_some());
    assert!(request_frame("\u{85}{\"id\":1,\"method\":\"m\"}").is_none());
    assert_eq!(query::js_trim("\u{85} x \u{feff}"), "\u{85} x");
}

/// Mounts the server as its own fiber over a capture transport.
struct TestServer {
    transport: Transport,
    slot: Arc<Mutex<Option<Arc<SdkServer>>>>,
}

impl Plugin for TestServer {
    fn name(&self) -> &str {
        "test-sdk-server"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["agents"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        *self.slot.lock().unwrap() = Some(install(ctx, &config, self.transport.clone())?);
        Ok(())
    }
}

#[tokio::test]
async fn unload_awaits_teardown_and_closes_admission() {
    // plugin-apply.spec.ts "stops serving on a bare fiber dispose (HMR-style unload)"
    let h = harness(vec![Reply::Hang]);
    let frames = h.frames.clone();
    let slot: Arc<Mutex<Option<Arc<SdkServer>>>> = Arc::default();
    let fiber = h
        .ctx
        .plugin(
            Arc::new(TestServer {
                transport: Transport::new(Arc::new(move |line: &str| {
                    let mut frame: Value = serde_json::from_str(line).unwrap();
                    frame["via"] = "fiber".into();
                    frames.lock().unwrap().push(frame);
                })),
                slot: slot.clone(),
            }),
            json!({}),
            // The harness already serves on the root scope.
            crate::plugin_host::context::Scope {
                isolate: [("sdkServer", "unload"), ("sdkSessionActivation", "unload")]
                    .into_iter()
                    .map(|(name, label)| (name.to_owned(), label.to_owned()))
                    .collect(),
                ..Default::default()
            },
        )
        .unwrap();
    let server = slot.lock().unwrap().clone().unwrap_or_else(|| panic!("not applied: {:?}", fiber.state()));
    let (lines, input) = mpsc::unbounded_channel();
    let task = tokio::spawn(server.clone().serve_lines(input));
    send(&lines, json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"cwd": h.cwd(), "provider": "mock", "model": "mock"}}));
    send(&lines, json!({"jsonrpc": "2.0", "id": 2, "method": "session/prompt", "params": {"sessionId": "hmr", "contentBlocks": [{"type": "text", "text": "hang"}]}}));
    h.frame("prompt", |f| f["id"] == 2 && f["via"] == "fiber").await;
    fiber.stop(&h.ctx);
    bounded("unload", h.ctx.root().settle()).await;
    // The unload owned the teardown: the server's agent is gone once the
    // disposer settled, and serving ended.
    assert!(h.agent("hmr").is_none());
    assert_eq!(server.shutdown().await.unwrap(), json!({}));
    bounded("serve after unload", task).await.unwrap().unwrap();
    let before = h.frames().len();
    let _ = lines.send(format!("{}\n", json!({"jsonrpc": "2.0", "id": 3, "method": "nope"})));
    tokio::time::sleep(Duration::from_millis(20)).await;
    assert_eq!(h.frames().len(), before);
}

#[tokio::test]
async fn malformed_prompt_content_fails_where_upstream_does() {
    // durablePromptContent: `blocks.filter(encodedImage)` throws after the
    // Session is opened, before any input is queued.
    let h = harness(vec![]);
    h.initialize().await;
    let cases = [
        (json!({"sessionId": "bad"}), "Cannot read properties of undefined (reading 'filter')"),
        (json!({"sessionId": "bad", "contentBlocks": null}), "Cannot read properties of null (reading 'filter')"),
        (json!({"sessionId": "bad", "contentBlocks": "text"}), "blocks.filter is not a function"),
        (json!({"sessionId": "bad", "contentBlocks": {}}), "blocks.filter is not a function"),
        (json!({"sessionId": "bad", "contentBlocks": [null]}), "Cannot read properties of null (reading 'type')"),
    ];
    for (value, expected) in cases {
        assert_eq!(h.call("session/prompt", value.clone()).await.unwrap_err(), expected, "{value}");
    }
    let agent = h.agent("bad").unwrap();
    assert!(!h.events("bad").iter().any(|e| e["type"] == "user/message" || e["type"] == "agent/inbox/spliced"));
    assert_eq!(agent.status(), AgentStatusKind::Idle);
}

#[tokio::test]
async fn only_a_string_provider_names_an_adapter() {
    // hasAdapterFor compares `entry.id === provider`.
    let h = harness(vec![]);
    assert_eq!(
        h.call("initialize", json!({"cwd": h.cwd(), "provider": ["mock"], "model": "m"})).await.unwrap_err(),
        "no adapter registered for provider \"mock\""
    );
}

#[cfg(windows)]
#[test]
fn initialize_resolves_windows_paths() {
    assert_eq!(resolve_path("C:\\work\\..\\repo"), "C:\\repo");
    assert_eq!(resolve_path("\\\\server\\share\\dir"), "\\\\server\\share\\dir");
}

// ---- spine-dependent (each flips when its ask lands) ----

struct BlockingTool;
impl crate::plugin_host::registries::tools::ToolHandler for BlockingTool {
    fn execute(
        &self,
        mut call: crate::plugin_host::registries::tools::ToolInvocation,
    ) -> BoxFuture<'static, crate::plugin_host::registries::tools::ToolOutcome> {
        Box::pin(async move {
            // Only cancellation of the call ends this tool.
            let _ = call.signal.wait_for(|aborted| *aborted).await;
            crate::plugin_host::registries::tools::ToolOutcome::error("aborted")
        })
    }
}

#[tokio::test]
async fn shutdown_cancels_a_tool_that_watches_its_call_signal() {
    let h = harness(vec![Reply::Call("block")]);
    let tools = h.ctx.get::<crate::plugin_host::registries::tools::Tools>("tools").unwrap();
    tools
        .register(
            &h.ctx,
            crate::plugin_host::registries::tools::ToolDefinition {
                name: "block".into(),
                description: "blocks".into(),
                parameters: json!({"type": "object"}),
                defer_loading: false,
            },
            Some(Arc::new(BlockingTool)),
        )
        .unwrap();
    h.initialize().await;
    h.prompt("tool", "call it").await.unwrap();
    for _ in 0..400 {
        if h.events("tool").iter().any(|e| e["type"] == "tool/call") {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let shutdown = tokio::time::timeout(Duration::from_secs(2), h.server.shutdown()).await;
    assert!(shutdown.is_ok(), "disposal never signalled the tool's caller signal");
}

#[tokio::test]
async fn idle_follows_replacement_work_started_by_an_idle_listener() {
    let h = harness(vec![Reply::Text("first"), Reply::Hang]);
    h.initialize().await;
    let started = Arc::new(AtomicBool::new(false));
    let ctx = h.ctx.clone();
    let flag = started.clone();
    let _listener = h
        .ctx
        .on::<AgentStatus>(Arc::new(move |agent: &AgentRef, status: &str| {
            if status == "idle" && !flag.swap(true, Ordering::SeqCst) {
                let live = ctx.get::<Agents>("agents").unwrap().get(&agent.id()).unwrap();
                live.followup(json!({"role": "user", "content": [{"type": "text", "text": "again"}], "source": {"kind": "user"}, "id": "m2"}))
                    .unwrap();
            }
        }))
        .unwrap();
    h.prompt("main", "hi").await.unwrap();
    let agent = h.agent("main").unwrap();
    for _ in 0..400 {
        if started.load(Ordering::SeqCst) {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    tokio::time::sleep(Duration::from_millis(20)).await;
    // The replacement driver is running: whenIdle must not resolve.
    let idle = tokio::time::timeout(Duration::from_millis(200), agent.when_idle()).await;
    assert!(idle.is_err(), "when_idle resolved while replacement work runs (status {:?})", agent.status());
}

#[tokio::test]
async fn shutdown_disposes_only_the_servers_agents() {
    let h = harness(vec![]);
    h.initialize().await;
    h.prompt("sdk", "hi").await.unwrap();
    h.agent("sdk").unwrap().when_idle().await;
    let agents = h.ctx.get::<Agents>("agents").unwrap();
    agents.create("other", &h.cwd(), "mock", "mock").await.unwrap();
    h.server.shutdown().await.unwrap();
    assert!(h.agent("sdk").is_none());
    assert!(h.agent("other").is_some(), "the SDK shutdown disposed an agent it does not own");
}

#[tokio::test]
async fn a_failed_creation_can_be_retried() {
    // server.spec.ts "coalesces concurrent session creation and retries a failed creation"
    let h = harness(vec![]);
    let failed = Arc::new(AtomicBool::new(false));
    let flag = failed.clone();
    let _listener = h
        .ctx
        .on::<crate::plugin_host::registries::agents::AgentCreated>(Arc::new(move |_agent: AgentRef| {
            let first = !flag.swap(true, Ordering::SeqCst);
            Box::pin(async move {
                if first {
                    Err("setup failed".to_owned())
                } else {
                    Ok(())
                }
            }) as BoxFuture<'static, Result<(), String>>
        }))
        .unwrap();
    h.initialize().await;
    assert_eq!(h.prompt("retry", "first").await.unwrap_err(), "setup failed");
    h.prompt("retry", "second").await.unwrap();
    assert_eq!(h.call("session/wait", json!({"sessionId": "retry"})).await.unwrap(), json!({}));
}

#[tokio::test]
async fn input_a_command_queues_from_a_spawned_task_completes_with_the_model_response() {
    // query-activity.ts: ownership follows the invocation across async work.
    use crate::plugin_host::registries::commands::{CommandDefinition, CommandResult};
    let h = harness(vec![Reply::Text("model answer")]);
    let commands = h.ctx.get::<Commands>("commands").unwrap();
    let ctx = h.ctx.clone();
    commands
        .register(
            &h.ctx,
            CommandDefinition {
                definition_id: Some("@deepseek-ai/dsh-command-goal".into()),
                name: "goal".into(),
                description: "g".into(),
                accepts_attachments: false,
                record_input: true,
                handler: Arc::new(move |invocation| {
                    let ctx = ctx.clone();
                    Box::pin(async move {
                        let id = invocation.agent.id();
                        // An async continuation keeps its invocation, as
                        // Node's AsyncLocalStorage does across awaits.
                        crate::plugin_host::Invocation::spawn(async move {
                            let live = ctx.get::<Agents>("agents").unwrap().get(&id).unwrap();
                            live.followup(json!({"role": "user", "content": [{"type": "text", "text": "do it"}], "source": {"kind": "user"}, "id": "q1"}))
                        })
                        .await
                        .unwrap()?;
                        Ok(CommandResult::Success { text: Some("command text".into()), source_event_seq: None })
                    })
                }),
            },
        )
        .unwrap();
    h.initialize().await;
    h.call("session/query", json!({"sessionId": "q", "contentBlocks": [{"type": "text", "text": "/goal finish"}]}))
        .await
        .unwrap();
    let done = h.frame("completion", |f| f["method"] == "session.query.completed").await;
    assert_eq!(done["params"]["finalResponse"], "model answer", "{done}");
}

#[tokio::test]
async fn resume_repairs_an_interrupted_turn_before_answering() {
    // resume.spec.ts "repairs an interrupted final turn before accepting new input"
    use crate::sqlite_sessions::SessionEventInput;
    let first = harness(vec![Reply::Text("first reply")]);
    first.initialize().await;
    first.prompt("interrupted", "first turn").await.unwrap();
    first.call("session/wait", json!({"sessionId": "interrupted"})).await.unwrap();
    first.server.shutdown().await.unwrap();
    // Leave a turn open in the durable log, as after a crash mid-turn.
    let persistence = first.ctx.get::<SessionPersistence>("sessionPersistence").unwrap();
    let handle = persistence.open("interrupted").unwrap();
    let input = |kind: &str, data: Value| SessionEventInput {
        event_type: kind.into(),
        data: serde_json::value::to_raw_value(&data).unwrap(),
        source_event_seqs: None,
        surface_op: None,
    };
    handle
        .append(vec![
            input("turn/start", json!({"turn": 2})),
            input("step/start", json!({"turn": 2, "step": 1})),
        ])
        .unwrap();
    handle.flush(None).await.unwrap();
    handle.close().await.unwrap();
    first.ctx.dispose_all().await;

    let second = harness_in(first.dir.clone(), vec![Reply::Text("continued")]);
    second.initialize().await;
    second.call("session/resume", json!({"sessionId": "interrupted"})).await.unwrap();
    // Before any new input or drive, the restored log already ends the turn.
    let last_end = |events: &[Value]| events.iter().rev().find(|e| e["type"] == "turn/end").cloned();
    let repaired = last_end(&second.events("interrupted")).unwrap();
    assert_eq!(repaired["data"]["turn"], 2, "{repaired}");
    assert_eq!(repaired["data"]["reason"]["kind"], "interrupted", "{repaired}");
    second.prompt("interrupted", "continue").await.unwrap();
    second.call("session/wait", json!({"sessionId": "interrupted"})).await.unwrap();
    let last = second.events("interrupted").last().cloned().unwrap();
    assert_eq!(last["type"], "turn/end", "{last}");
    assert_eq!(last["data"]["turn"], 3, "{last}");
    assert_eq!(last["data"]["reason"]["kind"], "completed", "{last}");
}

/// Register `/plan` (`@deepseek-ai/dsh-plan-mode`) with `handler`.
fn register_plan(
    h: &Harness,
    handler: impl Fn(AgentRef) -> Result<crate::plugin_host::registries::commands::CommandResult, String>
        + Send
        + Sync
        + 'static,
) {
    use crate::plugin_host::registries::commands::CommandDefinition;
    let handler = Arc::new(handler);
    h.ctx
        .get::<Commands>("commands")
        .unwrap()
        .register(
            &h.ctx,
            CommandDefinition {
                definition_id: Some("@deepseek-ai/dsh-plan-mode".into()),
                name: "plan".into(),
                description: "Plan".into(),
                accepts_attachments: false,
                record_input: true,
                handler: Arc::new(move |invocation| {
                    let result = handler(invocation.agent.clone());
                    Box::pin(async move { result })
                }),
            },
        )
        .unwrap();
}

#[tokio::test]
async fn a_state_only_command_completes_without_a_turn() {
    // query-activity.spec.ts "returns a state-only %s without a turn or idle"
    use crate::plugin_host::registries::commands::CommandResult;
    for (kind, reason) in [("success", "completed"), ("error", "error")] {
        let h = harness(vec![]);
        register_plan(&h, move |_| {
            Ok(match kind {
                "success" => CommandResult::Success { text: Some("native result".into()), source_event_seq: None },
                _ => CommandResult::Error { text: "native result".into() },
            })
        });
        h.initialize().await;
        let response = h
            .call("session/query", json!({"sessionId": "q", "contentBlocks": [{"type": "text", "text": "/plan"}]}))
            .await
            .unwrap();
        assert_eq!(response["kind"], "command", "{response}");
        assert_eq!(response["execution"]["result"]["kind"], kind, "{response}");
        assert_eq!(response["execution"]["result"]["text"], "native result", "{response}");
        let done = h.frame("completion", |f| f["method"] == "session.query.completed").await;
        assert_eq!(done["params"]["finalResponse"], "native result", "{done}");
        assert_eq!(done["params"]["finishReason"], reason, "{done}");
        assert_eq!(done["params"]["sessionId"], "q", "{done}");
        assert!(done["params"]["commandId"].is_string(), "{done}");
        assert!(!h.events("q").iter().any(|e| e["type"] == "turn/start"));
    }
}

#[tokio::test]
async fn a_command_that_queues_input_completes_with_the_model_reply() {
    // query-activity.spec.ts "waits for command-admitted input and returns its final model reply"
    use crate::plugin_host::registries::commands::CommandResult;
    let h = harness(vec![Reply::Text("the plan")]);
    let ctx = h.ctx.clone();
    register_plan(&h, move |agent| {
        let live = ctx.get::<Agents>("agents").unwrap().get(&agent.id()).unwrap();
        live.followup(json!({"role": "user", "content": [{"type": "text", "text": "plan the task"}], "source": {"kind": "user"}, "id": "p1"}))?;
        Ok(CommandResult::Success { text: Some("mode enabled".into()), source_event_seq: None })
    });
    h.initialize().await;
    h.call("session/query", json!({"sessionId": "q", "contentBlocks": [{"type": "text", "text": "/plan task"}]}))
        .await
        .unwrap();
    let done = h.frame("completion", |f| f["method"] == "session.query.completed").await;
    assert_eq!(done["params"]["finalResponse"], "the plan", "{done}");
    assert_eq!(done["params"]["finishReason"], "completed", "{done}");
    let frames = h.frames();
    let last = frames.len() - 1;
    assert_eq!(frames[last]["method"], "session.query.completed");
    assert_eq!(frames[last - 1]["method"], "session.status", "{:?}", &frames[last - 1]);
    assert_eq!(frames[last - 1]["params"]["status"], "idle");
}

#[tokio::test]
async fn settle_answers_released_requests_and_abandons_blocked_ones() {
    // serve_lines at exit: requests that teardown released still answer,
    // even when they need several more polls; requests still blocked are
    // abandoned instead of holding the process open.
    let mut requests = Requests::default();
    let answered = Arc::new(AtomicBool::new(false));
    let blocked_ran = Arc::new(AtomicBool::new(false));
    let (release, released) = tokio::sync::oneshot::channel::<()>();
    let (_hold, never) = tokio::sync::oneshot::channel::<()>();
    {
        let answered = answered.clone();
        requests
            .admit(async move {
                let _ = released.await;
                for _ in 0..3 {
                    tokio::task::yield_now().await;
                }
                answered.store(true, Ordering::SeqCst);
            })
            .await;
    }
    {
        let blocked_ran = blocked_ran.clone();
        requests
            .admit(async move {
                let _ = never.await;
                blocked_ran.store(true, Ordering::SeqCst);
            })
            .await;
    }
    release.send(()).unwrap();
    bounded("settle", requests.settle()).await;
    assert!(answered.load(Ordering::SeqCst), "a released request was abandoned");
    assert!(!blocked_ran.load(Ordering::SeqCst));
}

#[tokio::test]
async fn names_the_last_process_event_when_the_runtime_unloads() {
    // disposal-context.spec.ts "reports the last process event observed
    // before teardown" / "that no process event was observed": the texts,
    // reached here through a request after the root detached (the spec's
    // pending-wait sequence needs a running child; see the EOF test).
    for observed in [true, false] {
        let h = harness(vec![]);
        h.initialize().await;
        h.prompt("main", "hi").await.unwrap();
        h.agent("main").unwrap().when_idle().await;
        if observed {
            h.server.observe("stdin closed");
        }
        h.server.begin_unloading();
        // Events after unloading starts are not recorded.
        h.server.observe("SIGTERM");
        let agents = h.ctx.get::<Agents>("agents").unwrap();
        let main = agents.get("main").unwrap();
        agents.dispose_agent(&main).await.unwrap();
        let error = h.call("session/wait", json!({"sessionId": "main"})).await.unwrap_err();
        let prefix = "session agent was disposed outside the server: main; the runtime is shutting down; ";
        let context = error.strip_prefix(prefix).unwrap_or_else(|| panic!("{error}"));
        if observed {
            let at = context
                .strip_prefix("last process event before teardown: stdin closed at ")
                .unwrap_or_else(|| panic!("{error}"));
            let re = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}\.\d{3}Z$").unwrap();
            assert!(re.is_match(at), "{error}");
        } else {
            assert_eq!(context, "no process event was observed before teardown");
        }
    }
}

#[tokio::test]
async fn a_separate_write_after_initialize_sees_it_completed() {
    // Separate `data` events: Node drains microtasks between them, so
    // initialize's loader-settlement suspension ends before the next write's
    // prompt is dispatched (contrast the one-chunk case above).
    let h = harness(vec![Reply::Text("ok")]);
    let (lines, task) = h.serve();
    send(&lines, json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"cwd": h.cwd(), "provider": "mock", "model": "mock"}}));
    send(&lines, json!({"jsonrpc": "2.0", "id": 2, "method": "session/prompt", "params": {"sessionId": "main", "contentBlocks": [{"type": "text", "text": "hi"}]}}));
    let prompt = h.frame("prompt", |f| f["id"] == 2).await;
    assert!(prompt["result"]["messageId"].is_string(), "{prompt}");
    drop(lines);
    bounded("serve after EOF", task).await.unwrap().unwrap();
}

#[tokio::test]
async fn input_from_another_invocation_does_not_belong_to_a_running_command() {
    // query-activity.ts: only events appended under the command's own
    // invocation count; a client prompt that lands while a state-only
    // command runs is not its input.
    use crate::plugin_host::registries::commands::{CommandDefinition, CommandResult};
    let h = harness(vec![Reply::Text("model answer")]);
    let commands = h.ctx.get::<Commands>("commands").unwrap();
    let (release, released) = tokio::sync::watch::channel(false);
    commands
        .register(
            &h.ctx,
            CommandDefinition {
                definition_id: Some("@deepseek-ai/dsh-command-goal".into()),
                name: "goal".into(),
                description: "g".into(),
                accepts_attachments: false,
                record_input: true,
                handler: Arc::new(move |_invocation| {
                    let mut released = released.clone();
                    Box::pin(async move {
                        let _ = released.wait_for(|go| *go).await;
                        Ok(CommandResult::Success { text: Some("command text".into()), source_event_seq: None })
                    })
                }),
            },
        )
        .unwrap();
    h.initialize().await;
    let server = h.server.clone();
    let query = tokio::spawn(async move {
        server
            .handle("session/query", &params(json!({"sessionId": "q", "contentBlocks": [{"type": "text", "text": "/goal finish"}]})))
            .await
    });
    for _ in 0..200 {
        if h.agent("q").is_some() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    h.prompt("q", "unrelated").await.unwrap();
    tokio::time::sleep(Duration::from_millis(20)).await;
    release.send_replace(true);
    query.await.unwrap().unwrap();
    let done = h.frame("completion", |f| f["method"] == "session.query.completed").await;
    assert_eq!(done["params"]["finalResponse"], "command text", "{done}");
}

#[tokio::test]
async fn a_command_resolves_through_the_receiving_agents_scope() {
    // server.ts: `queryCommand(text, commands.list(rec.handle.agent))` and
    // `commands.execute(rec.handle.agent, ...)` resolve the receiving
    // agent's scoped shadow before the global definition.
    use crate::plugin_host::registries::commands::{CommandDefinition, CommandResult};
    struct Scoped(&'static str);
    impl Plugin for Scoped {
        fn name(&self) -> &str {
            "scoped-goal"
        }
        fn inject(&self) -> Inject {
            Inject::required(&["commands"])
        }
        fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
            let text = self.0;
            let commands = ctx.get::<Commands>("commands").unwrap();
            commands.register(ctx, goal(text))?;
            // The plan builtin under another name, only in this scope.
            let mut plan = goal("scoped plan");
            plan.name = "myplan".into();
            plan.definition_id = Some("@deepseek-ai/dsh-plan-mode".into());
            commands.register(ctx, plan)?;
            Ok(())
        }
    }
    fn goal(text: &'static str) -> CommandDefinition {
        CommandDefinition {
            definition_id: Some("@deepseek-ai/dsh-command-goal".into()),
            name: "goal".into(),
            description: "g".into(),
            accepts_attachments: false,
            record_input: false,
            handler: Arc::new(move |_invocation| {
                Box::pin(async move { Ok(CommandResult::Success { text: Some(text.into()), source_event_seq: None }) })
            }),
        }
    }
    let h = harness(vec![Reply::Text("model reply")]);
    let commands = h.ctx.get::<Commands>("commands").unwrap();
    commands.register(&h.ctx, goal("global goal")).unwrap();
    h.ctx
        .plugin(
            Arc::new(Scoped("scoped goal")),
            json!({}),
            crate::plugin_host::context::Scope { receiver: Some("scoped".into()), ..Default::default() },
        )
        .unwrap();
    h.initialize().await;
    for (session, expected) in [("scoped", "scoped goal"), ("other", "global goal")] {
        h.call("session/query", json!({"sessionId": session, "contentBlocks": [{"type": "text", "text": "/goal finish"}]}))
            .await
            .unwrap();
        let done = h
            .frame("completion", |f| f["method"] == "session.query.completed" && f["params"]["sessionId"] == session)
            .await;
        assert_eq!(done["params"]["finalResponse"], expected, "{done}");
    }
    // `/plan` resolves through the builtin alias to the command only the
    // receiving agent's scope has; elsewhere it is plain input.
    let scoped = h
        .call("session/query", json!({"sessionId": "scoped", "contentBlocks": [{"type": "text", "text": "/plan now"}]}))
        .await
        .unwrap();
    assert_eq!(scoped["kind"], "command", "{scoped}");
    let done = h
        .frame("completion", |f| {
            f["method"] == "session.query.completed" && f["params"]["finalResponse"] == "scoped plan"
        })
        .await;
    assert_eq!(done["params"]["sessionId"], "scoped");
    let plain = h
        .call("session/query", json!({"sessionId": "plain", "contentBlocks": [{"type": "text", "text": "/plan now"}]}))
        .await
        .unwrap();
    assert_eq!(plain["kind"], "prompt", "{plain}");
}

/// Windows CI (cycles 17-19): a `session/wait` woken by the disposal idle
/// suspended on `await undefined` (then `tokio::task::yield_now`, whose
/// wake-up waits for the scheduler's next park) and the teardown `settle`,
/// woken in the same scheduler tick, read it as blocked and aborted it, so
/// the wait never answered. Here the request itself wakes the settling task
/// right before its suspension: the request must still finish.
#[tokio::test]
async fn settle_lets_a_request_suspended_on_a_microtask_finish() {
    let mut requests = Requests::default();
    let gate = Arc::new(tokio::sync::Notify::new());
    let start = Arc::new(tokio::sync::Notify::new());
    let done = Arc::new(AtomicBool::new(false));
    {
        let (gate, start, done) = (gate.clone(), start.clone(), done.clone());
        requests
            .admit(async move {
                gate.notified().await;
                start.notify_one();
                microtask().await;
                done.store(true, Ordering::SeqCst);
            })
            .await;
    }
    let settler = tokio::spawn({
        let start = start.clone();
        async move {
            start.notified().await;
            requests.settle().await;
        }
    });
    tokio::task::yield_now().await;
    gate.notify_one();
    settler.await.unwrap();
    assert!(done.load(Ordering::SeqCst), "settle abandoned a runnable request");
}

// ------------------------------------------- image admission (server.spec.ts)

/// An attachment store that records `saveImages` and answers one reference
/// per image (`{ saveImages }` in server.spec.ts / commands.spec.ts).
struct RecordingStore {
    limits: crate::plugins::attachments::ImageLimits,
    saved: Mutex<Vec<(Vec<u8>, String, Option<String>)>>,
}

impl RecordingStore {
    fn provide(ctx: &Context) -> Arc<RecordingStore> {
        let store = Arc::new(RecordingStore {
            limits: crate::raster::Settings::default().limits,
            saved: Mutex::default(),
        });
        let service = crate::plugins::attachments::AttachmentsService(store.clone());
        ctx.provide("attachments", Arc::new(service), None).unwrap();
        store
    }
}

fn image_ref() -> Value {
    json!({"attachmentId": "sha256:image", "mediaType": "image/png", "bytes": 1, "width": 1, "height": 1, "name": "diagram.png"})
}

impl crate::plugins::attachments::AttachmentStore for RecordingStore {
    fn image_limits(&self) -> &crate::plugins::attachments::ImageLimits {
        &self.limits
    }
    fn validate_image(
        &self,
        _input: crate::plugins::attachments::ImageInput,
    ) -> BoxFuture<'_, crate::plugins::attachments::Result<()>> {
        Box::pin(async { Ok(()) })
    }
    fn save_image(
        &self,
        _input: crate::plugins::attachments::ImageInput,
    ) -> BoxFuture<'_, crate::plugins::attachments::Result<crate::plugins::attachments::AttachmentRef>> {
        Box::pin(std::future::pending())
    }
    fn save_images(
        &self,
        inputs: Vec<crate::plugins::attachments::ImageInput>,
    ) -> BoxFuture<'_, crate::plugins::attachments::Result<Vec<crate::plugins::attachments::AttachmentRef>>> {
        Box::pin(async move {
            let mut refs = Vec::new();
            for input in inputs {
                let name = match &input.name {
                    crate::wire::MaybeMissing::Present(name) => Some(String::from_utf16_lossy(&name.0)),
                    crate::wire::MaybeMissing::Missing => None,
                };
                let media = serde_json::to_value(input.media_type).unwrap().as_str().unwrap().to_owned();
                self.saved.lock().unwrap().push((input.data, media, name));
                refs.push(serde_json::from_value(image_ref()).unwrap());
            }
            Ok(refs)
        })
    }
    fn read_image(
        &self,
        _reference: crate::plugins::attachments::AttachmentRef,
        _signal: Option<crate::atomic_write::AbortSignal>,
    ) -> BoxFuture<'_, crate::plugins::attachments::Result<crate::plugins::attachments::StoredImage>> {
        Box::pin(std::future::pending())
    }
}

/// The content of the first user message queued into `id`'s Session.
fn queued_content(h: &Harness, id: &str) -> Value {
    h.events(id)
        .into_iter()
        .find_map(|event| match event["type"].as_str() {
            Some("agent/inbox/spliced") => event["data"]["inserted"]
                .as_array()
                .and_then(|inserted| inserted.iter().find(|message| message["source"]["kind"] == "user"))
                .map(|message| message["content"].clone()),
            Some("user/message") if event["data"]["source"]["kind"] == "user" => Some(event["data"]["content"].clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no user message in {:#?}", h.events(id)))
}

#[tokio::test]
async fn admits_sdk_images_before_the_message_enters_the_session() {
    for entry in ["prompt", "query", "image-only", "whitespace"] {
        let h = harness(vec![]);
        let store = RecordingStore::provide(&h.ctx);
        h.initialize().await;
        let text = match entry {
            "image-only" => "",
            "whitespace" => "  ",
            _ => "inspect",
        };
        let image = json!({"type": "image", "data": "AQ==", "mimeType": "image/png", "name": "diagram.png"});
        let blocks = if entry == "image-only" {
            json!([image])
        } else {
            json!([{"type": "text", "text": text}, image])
        };
        let method = if entry == "prompt" { "session/prompt" } else { "session/query" };
        h.call(method, json!({"sessionId": "image", "contentBlocks": blocks})).await.unwrap();
        assert_eq!(
            *store.saved.lock().unwrap(),
            [(vec![1u8], "image/png".to_owned(), Some("diagram.png".to_owned()))],
            "{entry}"
        );
        let mut expected = Vec::new();
        if entry != "image-only" {
            expected.push(json!({"type": "text", "text": text}));
        }
        expected.push(json!({"type": "image", "attachment": image_ref()}));
        assert_eq!(queued_content(&h, "image"), Value::Array(expected), "{entry}");
    }
}

#[tokio::test]
async fn rejects_inline_sdk_images_when_the_composition_has_no_attachment_store() {
    let h = harness(vec![]);
    h.initialize().await;
    let error = h
        .call(
            "session/prompt",
            json!({"sessionId": "image", "contentBlocks": [{"type": "image", "data": "AQ==", "mimeType": "image/png"}]}),
        )
        .await
        .unwrap_err();
    assert_eq!(error, "SDK image prompt requires an attachment store");
    assert!(!h.events("image").iter().any(|e| e["type"] == "user/message" || e["type"] == "agent/inbox/spliced"));
}

#[tokio::test]
async fn non_canonical_sdk_images_fail_admission() {
    // admitEncodedImages: canonical base64 before `saveImages`.
    let h = harness(vec![]);
    let store = RecordingStore::provide(&h.ctx);
    h.initialize().await;
    let error = h
        .call(
            "session/prompt",
            json!({"sessionId": "image", "contentBlocks": [{"type": "image", "data": "AQ", "mimeType": "image/png"}]}),
        )
        .await
        .unwrap_err();
    assert_eq!(error, "Image upload is not canonical base64.");
    assert!(store.saved.lock().unwrap().is_empty());
}

#[tokio::test]
async fn admits_named_images_through_the_native_command_executor() {
    use crate::plugin_host::registries::commands::{CommandDefinition, CommandResult};
    for order in ["image-first", "text-first"] {
        let h = harness(vec![]);
        h.initialize().await;
        let store = RecordingStore::provide(&h.ctx);
        let seen: Arc<Mutex<Vec<(String, Vec<Value>)>>> = Arc::default();
        let sink = seen.clone();
        h.ctx
            .get::<Commands>("commands")
            .unwrap()
            .register(
                &h.ctx,
                CommandDefinition {
                    definition_id: Some("@deepseek-ai/dsh-plan-mode".into()),
                    name: "plan".into(),
                    description: "Plan".into(),
                    accepts_attachments: true,
                    record_input: true,
                    handler: Arc::new(move |invocation| {
                        sink.lock().unwrap().push((invocation.raw_input.clone(), invocation.attachments.clone()));
                        Box::pin(async { Ok(CommandResult::Success { text: None, source_event_seq: None }) })
                    }),
                },
            )
            .unwrap();
        let image = json!({"type": "image", "data": "AQ==", "mimeType": "image/png", "name": "diagram.png"});
        let text = json!({"type": "text", "text": "/plan inspect"});
        let blocks = if order == "image-first" { json!([image, text]) } else { json!([text, image]) };
        let response = h.call("session/query", json!({"sessionId": "images", "contentBlocks": blocks})).await.unwrap();
        assert_eq!(response["kind"], "command", "{order}: {response}");
        assert_eq!(response["execution"]["result"]["kind"], "success", "{order}: {response}");
        assert_eq!(
            *store.saved.lock().unwrap(),
            [(vec![1u8], "image/png".to_owned(), Some("diagram.png".to_owned()))],
            "{order}"
        );
        assert_eq!(
            *seen.lock().unwrap(),
            [(" inspect".to_owned(), vec![json!({"type": "image", "attachment": image_ref()})])],
            "{order}"
        );
    }
}

#[tokio::test]
async fn a_refused_command_attachment_settles_as_an_error_result() {
    // commands: an AttachmentError during admission settles the command
    // (`command/done` kind error) before the handler runs.
    use crate::plugin_host::registries::commands::{CommandDefinition, CommandResult};
    let h = harness(vec![]);
    h.initialize().await;
    RecordingStore::provide(&h.ctx);
    let ran = Arc::new(AtomicUsize::new(0));
    let counter = ran.clone();
    h.ctx
        .get::<Commands>("commands")
        .unwrap()
        .register(
            &h.ctx,
            CommandDefinition {
                definition_id: Some("@deepseek-ai/dsh-plan-mode".into()),
                name: "plan".into(),
                description: "Plan".into(),
                accepts_attachments: true,
                record_input: true,
                handler: Arc::new(move |_| {
                    counter.fetch_add(1, Ordering::SeqCst);
                    Box::pin(async { Ok(CommandResult::Success { text: None, source_event_seq: None }) })
                }),
            },
        )
        .unwrap();
    let blocks = json!([{"type": "text", "text": "/plan inspect"}, {"type": "image", "data": "AQ", "mimeType": "image/png"}]);
    let response = h.call("session/query", json!({"sessionId": "bad", "contentBlocks": blocks})).await.unwrap();
    assert_eq!(
        response["execution"]["result"],
        json!({"kind": "error", "text": "Image upload is not canonical base64."}),
        "{response}"
    );
    assert_eq!(ran.load(Ordering::SeqCst), 0);
}

// ------------------------------------- resume permissionMode (resume.spec.ts)

fn mount_permissions(h: &Harness) {
    mount_permissions_with(h, "danger-full-access", "never");
}

/// resume.spec.ts `withPermissions`: sandbox policy `mode`, a shell that
/// reports it, approval `policy`, permission presets.
fn mount_permissions_with(h: &Harness, mode: &'static str, policy: &str) {
    struct UnusedShell(&'static str);
    impl ServiceBridge for UnusedShell {
        fn project(&self) -> Option<Value> {
            // `get sandboxMode() { return this.ctx.sandboxPolicy.defaultMode }`
            Some(json!({"sandboxMode": self.0}))
        }
    }
    h.ctx.provide("shell", Arc::new(()), Some(Arc::new(UnusedShell(mode)))).unwrap();
    for (name, config) in [
        ("@deepseek-ai/dsh-sandbox-policy", json!({"mode": mode, "workspaceRoot": h.cwd()})),
        ("@deepseek-ai/dsh-user-approval", json!({"policy": policy})),
        ("@deepseek-ai/dsh-permission-presets", json!({})),
    ] {
        let plugin = crate::plugins::permissions::plugin(name).unwrap();
        let fiber = h.ctx.plugin(plugin, config, Default::default()).unwrap();
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
    }
}

/// A Session `saved` persisted under `dir` by a server that then shut down.
async fn saved_session(dir: &Arc<tempfile::TempDir>) {
    let first = harness_in(dir.clone(), vec![Reply::Text("remembered")]);
    first.initialize().await;
    first.prompt("saved", "remember").await.unwrap();
    first.call("session/wait", json!({"sessionId": "saved"})).await.unwrap();
    first.call("shutdown", json!({})).await.unwrap();
    first.ctx.dispose_all().await;
}

#[tokio::test]
async fn rejects_unsupported_permission_overrides_before_opening_history_and_permits_retry() {
    let dir = Arc::new(temp_dir());
    saved_session(&dir).await;
    let h = harness_in(dir, vec![]);
    h.initialize().await;
    assert_eq!(
        h.call("session/resume", json!({"sessionId": "saved", "permissionMode": "danger-full-access"})).await.unwrap_err(),
        "session/resume permissionMode requires the permission-presets service"
    );
    mount_permissions(&h);
    // The preset resolves before history is read: a missing Session with an
    // unknown preset reports the preset.
    let missing = h
        .call("session/resume", json!({"sessionId": "missing", "permissionMode": "unknown"}))
        .await
        .unwrap_err();
    assert!(missing.contains("unknown preset"), "{missing}");
    let unknown = h
        .call("session/resume", json!({"sessionId": "saved", "permissionMode": "unknown"}))
        .await
        .unwrap_err();
    assert!(unknown.contains("unknown preset"), "{unknown}");
    assert!(h.agent("saved").is_none());
    h.call("session/resume", json!({"sessionId": "saved", "permissionMode": "danger-full-access"})).await.unwrap();
    assert!(h.agent("saved").is_some());
}

#[tokio::test]
async fn applies_an_explicit_permission_preset_before_resumed_execution() {
    let dir = Arc::new(temp_dir());
    saved_session(&dir).await;
    let h = harness_in(dir, vec![]);
    // Defaults derive workspace-write: only the explicit override yields
    // danger-full-access.
    mount_permissions_with(&h, "workspace-write", "ask");
    h.initialize().await;
    h.call("session/resume", json!({"sessionId": "saved", "permissionMode": "danger-full-access"})).await.unwrap();
    let agent: AgentRef = h.agent("saved").unwrap();
    let presets = h.ctx.get::<PermissionPresetService>("permissionPresets").unwrap();
    assert_eq!(presets.current(&agent).unwrap(), "danger-full-access");
    let presets_logged: Vec<Value> = h
        .events("saved")
        .into_iter()
        .filter(|event| event["type"] == "permission/preset")
        .map(|event| event["data"]["preset"].clone())
        .collect();
    assert_eq!(presets_logged.last(), Some(&json!("danger-full-access")), "{presets_logged:?}");
}

/// server.ts `session/created` → `subagent.started` (only a new Session
/// whose header is `origin: subagent` with a `parentSession`, before the
/// child's own setup events) and `subagent/end` → `subagent.finished` (only
/// `local` runs; `status` from `successStatus`).
#[tokio::test]
async fn reports_in_process_subagent_starts_and_finishes() {
    use crate::plugin_host::registries::agents::{AgentMeta, AgentSetup, CreateAgentOptions};
    use crate::plugins::subagent::lifecycle::emit_scoped;
    let h = harness(vec![]);
    h.initialize().await;
    let agents = h.ctx.get::<Agents>("agents").unwrap();
    agents.create("root", &h.cwd(), "mock", "mock").await.unwrap();
    let setup: AgentSetup = Box::new(|_ctx: Context, agent: AgentRef| {
        let appended = agent.append("subagent/descriptor", json!({"provider": "spawn"}), None, false).map(drop);
        Box::pin(async move { appended })
    });
    let child = agents
        .create_with(
            &h.ctx,
            CreateAgentOptions {
                session_id: "child".into(),
                meta: AgentMeta {
                    cwd: Some(h.cwd()),
                    parent_session: Some("root".into()),
                    origin: Some("subagent".into()),
                    delegation_depth: 1,
                    ..AgentMeta::default()
                },
                setup: Some(setup),
                ..CreateAgentOptions::default()
            },
        )
        .await
        .unwrap();
    // Not a subagent: a parented Session of another origin.
    agents
        .create_with(
            &h.ctx,
            CreateAgentOptions {
                session_id: "other".into(),
                meta: AgentMeta { cwd: Some(h.cwd()), parent_session: Some("root".into()), ..AgentMeta::default() },
                ..CreateAgentOptions::default()
            },
        )
        .await
        .unwrap();
    let frames = h.frames();
    let started: Vec<&Value> = frames.iter().filter(|f| f["method"] == "subagent.started").collect();
    assert_eq!(started, vec![&json!({"jsonrpc": "2.0", "method": "subagent.started", "params": {"parentSessionId": "root", "childSessionId": "child"}})]);
    let started_at = frames.iter().position(|f| f["method"] == "subagent.started").unwrap();
    let descriptor_at = frames
        .iter()
        .position(|f| f["params"]["sessionId"] == "child" && f["params"]["event"]["type"] == "subagent/descriptor")
        .unwrap();
    assert!(started_at < descriptor_at, "{frames:#?}");
    let info = |stop: &str, local: bool| {
        json!({"runId": "r", "provider": "spawn", "parentSessionId": "root", "id": "child", "local": local, "stopReason": stop})
    };
    emit_scoped(&h.ctx, false, &info("completed", false), "root");
    let mut last = info("max-tokens", true);
    last["lastAssistantMessage"] = json!([{"type": "text", "text": "partial"}]);
    emit_scoped(&h.ctx, false, &last, "root");
    emit_scoped(&h.ctx, false, &info("completed", true), "root");
    let finished: Vec<Value> =
        h.frames().into_iter().filter(|f| f["method"] == "subagent.finished").map(|f| f["params"].clone()).collect();
    assert_eq!(
        finished,
        vec![
            json!({"provider": "spawn", "agentId": "child", "parentSessionId": "root", "childSessionId": "child",
                   "status": "error", "stopReason": "max-tokens", "lastAssistantMessage": [{"type": "text", "text": "partial"}]}),
            json!({"provider": "spawn", "agentId": "child", "parentSessionId": "root", "childSessionId": "child",
                   "status": "ok", "stopReason": "completed"}),
        ]
    );
    agents.dispose_agent(&child).await.unwrap();
}

/// resume.spec.ts "restores a non-main identity, preserves history and
/// origin, and appends a new turn": the restored log keeps its history, then
/// gains the restore marker (session index.ts constructor) and the
/// initialized route's selection, with no request; a log that already ends
/// in the marker gains no second one.
#[tokio::test]
async fn resume_marks_the_restored_seed_and_selects_the_initialized_route() {
    let first = harness(vec![Reply::Text("remembered")]);
    first.initialize().await;
    first.prompt("saved-session", "remember kiwi").await.unwrap();
    first.call("session/wait", json!({"sessionId": "saved-session"})).await.unwrap();
    let original = first.events("saved-session");
    first.server.shutdown().await.unwrap();
    first.ctx.dispose_all().await;

    let second = harness_in(first.dir.clone(), vec![Reply::Text("again")]);
    second
        .call("initialize", json!({"cwd": second.cwd(), "provider": "mock", "model": "resumed-model", "maxTokens": 123}))
        .await
        .unwrap();
    second.call("session/resume", json!({"sessionId": "saved-session"})).await.unwrap();
    let restored = second.events("saved-session");
    assert_eq!(restored[..original.len()], original[..]);
    let suffix: Vec<(&Value, &Value)> =
        restored[original.len()..].iter().map(|event| (&event["type"], &event["data"])).collect();
    assert_eq!(
        suffix,
        [
            (&json!("session/end-seed"), &json!({})),
            (&json!("model/selection"), &json!({"provider": "mock", "model": "resumed-model"})),
        ]
    );
    second.server.shutdown().await.unwrap();
    second.ctx.dispose_all().await;

    // The same route again: nothing to select, so the log ends in the marker;
    // restoring it once more adds no further marker.
    for round in 0..2 {
        let next = harness_in(first.dir.clone(), vec![]);
        next.call("initialize", json!({"cwd": next.cwd(), "provider": "mock", "model": "resumed-model"}))
            .await
            .unwrap();
        next.call("session/resume", json!({"sessionId": "saved-session"})).await.unwrap();
        let events = next.events("saved-session");
        let markers = events.iter().filter(|event| event["type"] == "session/end-seed").count();
        assert_eq!((round, markers, &events.last().unwrap()["type"]), (round, 2, &json!("session/end-seed")));
        next.server.shutdown().await.unwrap();
        next.ctx.dispose_all().await;
    }
}

/// resume.spec.ts "applies the initialized route and effort on resume":
/// the route replaces the restored selection; a route without an effort
/// keeps the restored effort only for the same provider and model.
#[tokio::test]
async fn applies_the_initialized_route_and_effort_on_resume() {
    use crate::plugin_host::registries::agents::ModelSelection;
    for (model, effort, expected) in [("mock", None, Some("high")), ("other", None, None), ("mock", Some("low"), Some("low"))] {
        let first = harness(vec![Reply::Text("remembered")]);
        first.initialize().await;
        first.prompt("saved-effort", "remember").await.unwrap();
        first.call("session/wait", json!({"sessionId": "saved-effort"})).await.unwrap();
        first
            .agent("saved-effort")
            .unwrap()
            .select_model(&ModelSelection { provider: "mock".into(), model: "mock".into(), reasoning_effort: Some("high".into()) })
            .unwrap();
        first.server.shutdown().await.unwrap();
        first.ctx.dispose_all().await;

        let second = harness_in(first.dir.clone(), vec![]);
        let mut init = json!({"cwd": second.cwd(), "provider": "mock", "model": model});
        if let Some(effort) = effort {
            init["reasoningEffort"] = json!(effort);
        }
        second.call("initialize", init).await.unwrap();
        second.call("session/resume", json!({"sessionId": "saved-effort"})).await.unwrap();
        assert_eq!(
            second.agent("saved-effort").unwrap().current_selection(),
            Some(ModelSelection { provider: "mock".into(), model: model.into(), reasoning_effort: expected.map(Into::into) }),
            "{model} / {effort:?}"
        );
        second.server.shutdown().await.unwrap();
        second.ctx.dispose_all().await;
    }
}
