//! MCP cases against a real stdio MCP server process: this test binary
//! re-executed as a scripted fixture server (`fixture_server`). The modern
//! fixture answers with the responses recorded from the original's
//! `tests/fixture-server.ts` under `@modelcontextprotocol/server` 2.2.0; the
//! legacy fixture with those of a 2025-11-25 server. Client→server lines are
//! compared with the lines the original SDK client wrote in the same
//! scenarios, recorded through a logging stdio proxy under Node. That proxy
//! re-serializes each line (`JSON.parse` / `JSON.stringify`), so the
//! recordings pin the order and JSON content of the outgoing messages, not
//! their original bytes, and they say nothing about response fidelity,
//! Windows child cleanup or the HTTP/SSE transport. The module runs on Unix
//! only (the fixture talks over fd 3).
#![cfg(unix)]
use super::client::tools::public_tool_name;
use super::wire::client::{Client, ClientOptions, RequestOptions};
use super::wire::error::ErrorValue;
use super::wire::runtime;
use super::wire::signal::AbortSignal;
use super::wire::stdio::{default_environment, merge_env, StdioParams, StdioTransport};
use crate::plugin_host::context::Scope;
use crate::plugin_host::registries::tools::Tools;
use crate::plugin_host::registries::{AgentHandle, AgentRef, AgentStatusKind};
use crate::plugin_host::{Context, FiberState, Plugin, Root, RootFacts};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::io::{BufRead, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

const CHILD: &str = "DSH_MCP_FIXTURE";
const CHILD_LOG: &str = "DSH_MCP_FIXTURE_LOG";
const FIXTURE_TEST: &str = "plugins::mcp::tests::fixture_server";

// ------------------------------------------------------------ the fixture

/// The fixture server: runs only in a child started with `DSH_MCP_FIXTURE`.
/// libtest owns stdout for its own report, so the protocol goes to fd 3,
/// which the launching shell points at the child's real stdout.
#[test]
fn fixture_server() {
    let Ok(script) = std::env::var(CHILD) else { return };
    let script: Value = serde_json::from_str(&script).unwrap();
    serve(&script);
    std::process::exit(0);
}

fn serve(script: &Value) {
    use std::os::fd::FromRawFd;
    let out = Arc::new(Mutex::new(unsafe { std::fs::File::from_raw_fd(3) }));
    let log = std::env::var(CHILD_LOG).ok();
    let modern = script["era"] == "modern";
    let send = {
        let out = out.clone();
        move |message: Value| {
            let mut out = out.lock().unwrap();
            let _ = writeln!(out, "{message}");
            let _ = out.flush();
        }
    };
    let stdin = std::io::stdin();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if let Some(log) = &log {
            // A sibling started as its case ends may find the scratch gone.
            if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(log) {
                let _ = writeln!(file, "{}\t{line}", std::process::id());
            }
        }
        let message: Value = serde_json::from_str(&line).unwrap();
        let (Some(id), Some(method)) = (message.get("id").cloned(), message["method"].as_str()) else {
            continue;
        };
        let reply = |result: Value| json!({"jsonrpc": "2.0", "id": id, "result": result});
        let fail = |code: i64, text: &str| json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": text}});
        match method {
            "server/discover" if !modern => send(fail(-32601, "Method not found")),
            "server/discover" => send(reply(script["discover"].clone())),
            "initialize" => send(reply(script["initialize"].clone())),
            "ping" => send(reply(json!({}))),
            "subscriptions/listen" => send(json!({
                "jsonrpc": "2.0",
                "method": "notifications/subscriptions/acknowledged",
                "params": {"notifications": message["params"]["notifications"], "_meta": {"io.modelcontextprotocol/subscriptionId": id}},
            })),
            "tools/list" => {
                let pages = script["pages"].as_array().unwrap();
                let index = message["params"]["cursor"]
                    .as_str()
                    .and_then(|cursor| cursor.strip_prefix('p'))
                    .map_or(0, |n| n.parse::<usize>().unwrap() - 1);
                let mut result = script["listResult"].clone();
                result["tools"] = pages[index].clone();
                if index + 1 < pages.len() {
                    result["nextCursor"] = json!(format!("p{}", index + 2));
                }
                send(reply(result));
            }
            "tools/call" => {
                let name = message["params"]["name"].as_str().unwrap_or_default().to_owned();
                let Some(answer) = script["calls"].get(&name).cloned() else {
                    send(fail(-32602, &format!("Tool {name} not found")));
                    continue;
                };
                let send = send.clone();
                let out = out.clone();
                let id = id.clone();
                let arguments = message["params"]["arguments"].clone();
                std::thread::spawn(move || {
                    let answer = if answer["sum"] == true {
                        let sum = arguments["a"].as_f64().unwrap_or(f64::NAN) + arguments["b"].as_f64().unwrap_or(f64::NAN);
                        let text = if sum.fract() == 0.0 { format!("{}", sum as i64) } else { sum.to_string() };
                        text_result(&text)
                    } else {
                        answer
                    };
                    if answer["flood"] == true {
                        // 11 MiB without a line break: past the 10 MiB frame cap.
                        let chunk = vec![b'x'; 1 << 20];
                        for _ in 0..11 {
                            let mut out = out.lock().unwrap();
                            if out.write_all(&chunk).is_err() {
                                return;
                            }
                        }
                        let _ = out.lock().unwrap().flush();
                        std::thread::sleep(Duration::from_secs(30));
                        return;
                    }
                    if answer["wrongIdFirst"] == true {
                        // A response whose id is the text "<id>.5": `Number("1.5")`
                        // matches no pending request.
                        let text_id = format!("{}.5", id);
                        send(json!({"jsonrpc": "2.0", "id": text_id, "result": text_result("wrong")["result"]}));
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    if let Some(ms) = answer["delayMs"].as_u64() {
                        std::thread::sleep(Duration::from_millis(ms));
                    }
                    let mut response = json!({"jsonrpc": "2.0", "id": id});
                    match answer.get("error") {
                        Some(error) => response["error"] = error.clone(),
                        None => response["result"] = answer["result"].clone(),
                    }
                    send(response);
                    if let Some(code) = answer["exit"].as_i64() {
                        std::thread::sleep(Duration::from_millis(25));
                        std::process::exit(code as i32);
                    }
                });
            }
            other => match script["methods"].get(other) {
                Some(result) => send(reply(result.clone())),
                None => send(fail(-32601, "Method not found")),
            },
        }
    }
}

fn server_meta() -> Value {
    json!({"io.modelcontextprotocol/serverInfo": {"name": "fixture-server", "version": "1.0.0"}})
}

fn complete(mut result: Value) -> Value {
    result["resultType"] = json!("complete");
    result["_meta"] = server_meta();
    result
}

/// A cacheable modern result in the recorded server's key order.
fn cached(mut result: Value) -> Value {
    result["resultType"] = json!("complete");
    result["ttlMs"] = json!(0);
    result["cacheScope"] = json!("private");
    result["_meta"] = server_meta();
    result
}

fn text_result(text: &str) -> Value {
    json!({"result": complete(json!({"content": [{"type": "text", "text": text}]}))})
}

fn object_schema(properties: Value, required: &[&str]) -> Value {
    let mut schema = json!({"type": "object", "$schema": "https://json-schema.org/draft/2020-12/schema", "properties": properties});
    if !required.is_empty() {
        schema["required"] = json!(required);
    }
    schema
}

/// tests/fixture-server.ts, as `@modelcontextprotocol/server` 2.2.0 serves
/// it (the `tools/list` and `tools/call` results are the recorded ones),
/// plus the `slow` tool of the recorded cancellation scenario.
fn modern_fixture(instructions: Option<&str>, resources: bool) -> Value {
    let tool = |name: &str, title: &str, description: &str, schema: Value| {
        json!({"name": name, "title": title, "description": description, "inputSchema": schema})
    };
    let mut discover = json!({"supportedVersions": ["2026-07-28"], "capabilities": {"tools": {"listChanged": true}}});
    if resources {
        discover["capabilities"]["resources"] = json!({});
    }
    if let Some(text) = instructions {
        discover["instructions"] = json!(text);
    }
    discover["resultType"] = json!("complete");
    discover["ttlMs"] = json!(0);
    discover["cacheScope"] = json!("private");
    discover["_meta"] = server_meta();
    json!({
        "era": "modern",
        "discover": discover,
        "listResult": {"resultType": "complete", "ttlMs": 0, "cacheScope": "private", "_meta": server_meta()},
        "pages": [[
            tool("add", "Add Tool", "Adds two numbers.", object_schema(json!({"a": {"type": "number", "description": "First number"}, "b": {"type": "number", "description": "Second number"}}), &["a", "b"])),
            tool("greet", "Greet Tool", "Greets a person by name.", object_schema(json!({"name": {"type": "string", "description": "Name to greet"}}), &["name"])),
            tool("fail", "Fail Tool", "Always returns an error.", object_schema(json!({}), &[])),
            tool("image", "Image Tool", "Returns an image content block.", object_schema(json!({}), &[])),
            tool("crash", "Crash Tool", "Replies, then exits the server process (crash-recovery test).", object_schema(json!({}), &[])),
            tool("admin.reset", "Admin Reset Tool", "Tool with a dotted name (normalization test).", object_schema(json!({}), &[])),
            json!({"name": "slow", "description": "slow", "inputSchema": object_schema(json!({}), &[])}),
        ]],
        "calls": {
            // Computed, as the recorded server does (add(1,2) answered "3").
            "add": json!({"sum": true}),
            "greet": text_result("Hello, World!"),
            "fail": {"result": complete(json!({"content": [{"type": "text", "text": "Something went wrong"}], "isError": true}))},
            "image": {"result": complete(json!({"content": [
                {"type": "text", "text": "Here is an image:"},
                {"type": "image", "data": "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAIAAACQd1PeAAAADElEQVR4nGP4z8AAAAMBAQDJ/pLvAAAAAElFTkSuQmCC", "mimeType": "image/png"},
                {"type": "text", "text": "End of image."},
            ]}))},
            "crash": {"result": complete(json!({"content": [{"type": "text", "text": "crashing"}]})), "exit": 7},
            "admin.reset": text_result("reset done"),
            "slow": {"result": complete(json!({"content": [{"type": "text", "text": "done"}]})), "delayMs": 3000},
            "badargs": {"result": complete(json!({"content": [{"type": "text", "text": "Input validation error: Invalid arguments for tool add: a: Invalid input: expected number, received string, b: Invalid input: expected number, received undefined"}], "isError": true}))},
        },
        "methods": {
            // As @modelcontextprotocol/server 2.2.0 answers (trace/res.log).
            "resources/list": cached(json!({"resources": [{"uri": "mem://note", "name": "note"}]})),
            "resources/templates/list": cached(json!({"resourceTemplates": [{"uriTemplate": "mem://{id}", "name": "by id"}]})),
            "resources/read": cached(json!({"contents": [{"uri": "mem://note", "blob": "AAECAw=="}]})),
        },
    })
}

/// The recorded legacy server: two `tools/list` pages and a protocol error.
fn legacy_fixture() -> Value {
    json!({
        "era": "legacy",
        "initialize": {"protocolVersion": "2025-11-25", "capabilities": {"tools": {"listChanged": true}}, "serverInfo": {"name": "legacy", "version": "2"}, "instructions": "legacy hint"},
        "listResult": {},
        "pages": [[{"name": "a", "inputSchema": {"type": "object"}}], [{"name": "b", "inputSchema": {"type": "object"}}]],
        "calls": {
            "a": {"error": {"code": -32602, "message": "bad args", "data": {"x": 1}}},
            "b": {"result": {"content": [{"type": "text", "text": "b ok"}]}},
        },
    })
}

struct Fixture {
    dir: tempfile::TempDir,
}

/// Scratch space of these cases, never the system temp directory.
fn scratch() -> PathBuf {
    let base = std::env::var_os("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target"))
        .join("mcp-tests");
    std::fs::create_dir_all(&base).unwrap();
    base
}

impl Fixture {
    fn new() -> Self {
        Fixture {
            dir: tempfile::Builder::new().prefix("mcp-").tempdir_in(scratch()).unwrap(),
        }
    }

    fn log(&self) -> PathBuf {
        self.dir.path().join("c2s.log")
    }

    /// `(command, args, env)` that start the fixture with `script`.
    fn launch(&self, script: &Value) -> (String, Vec<String>, Vec<(String, String)>) {
        let exe = std::env::current_exe().unwrap().to_string_lossy().into_owned();
        let args = vec![
            "-c".into(),
            "exec \"$0\" \"$@\" 3>&1 1>&2".into(),
            exe,
            "--exact".into(),
            FIXTURE_TEST.into(),
            "--nocapture".into(),
            "--test-threads=1".into(),
            "-q".into(),
        ];
        let env = vec![
            (CHILD.into(), script.to_string()),
            (CHILD_LOG.into(), self.log().to_string_lossy().into_owned()),
        ];
        ("/bin/sh".into(), args, env)
    }

    /// The `mcp-client` configuration of a stdio server running `script`.
    fn config(&self, server: &str, script: &Value, extra: Value) -> Value {
        let (command, args, env) = self.launch(script);
        let mut config = json!({
            "transport": "stdio",
            "serverName": server,
            "command": command,
            "args": args,
            "env": env.into_iter().map(|(key, value)| (key, Value::String(value))).collect::<serde_json::Map<_, _>>(),
            "toolCallTimeoutMs": 15000,
            "startupTimeoutMs": 30000,
            "failOnStartupError": false,
        });
        if let (Some(config), Value::Object(extra)) = (config.as_object_mut(), extra) {
            config.extend(extra);
        }
        config
    }

    /// Client→server lines in arrival order, with the process that read each.
    fn lines(&self) -> Vec<(String, String)> {
        std::fs::read_to_string(self.log())
            .unwrap_or_default()
            .lines()
            .map(|line| {
                let (pid, text) = line.split_once('\t').unwrap();
                (pid.to_owned(), text.to_owned())
            })
            .collect()
    }
}

fn stdio(fixture: &Fixture, script: &Value) -> Arc<StdioTransport> {
    let (command, args, env) = fixture.launch(script);
    StdioTransport::new(StdioParams {
        command,
        args,
        env: merge_env(default_environment(), &env),
        cwd: String::new(),
        stderr_ignore: false,
    })
}

fn sdk_client() -> Client {
    Client::new(ClientOptions {
        name: "dsh-mcp-client".into(),
        version: "0.0.1".into(),
        tools_changed: Some(Arc::new(|| {})),
    })
}

fn options(timeout_ms: u64, signal: Option<AbortSignal>) -> RequestOptions {
    RequestOptions {
        timeout_ms: Some(timeout_ms),
        signal,
    }
}

const META: &str = r#""_meta":{"io.modelcontextprotocol/protocolVersion":"2026-07-28","io.modelcontextprotocol/clientInfo":{"name":"dsh-mcp-client","version":"0.0.1"},"io.modelcontextprotocol/clientCapabilities":{}}"#;

// -------------------------------------------------------- wire scenarios

/// trace/drive.mjs against the modern server (recorded m.log): the probe on
/// a disposable sibling, the listen subscription, a listing, a call, an
/// aborted call and a timed-out call, each cancelled with the recorded reason.
#[test]
fn modern_session_writes_the_recorded_lines() {
    let fixture = Fixture::new();
    let script = modern_fixture(Some("Use add."), false);
    let transport = stdio(&fixture, &script);
    let client = sdk_client();
    let outcome: Result<(), ErrorValue> = runtime::block_on({
        let client = client.clone();
        async move {
            client.connect(transport, Some(30000), None, None).await?;
            assert_eq!(client.instructions().as_deref(), Some("Use add."));
            assert_eq!(client.server_version(), Some(json!({"name": "fixture-server", "version": "1.0.0"})));
            assert_eq!(client.server_capabilities(), Some(json!({"tools": {"listChanged": true}})));
            let tools = client.list_tools(options(60000, None)).await?;
            assert_eq!(tools["tools"].as_array().unwrap().len(), 7);
            let added = client.call_tool("add", json!({"a": 1, "b": 2}), options(5000, None)).await?;
            assert_eq!(added["content"], json!([{"type": "text", "text": "3"}]));
            let signal = AbortSignal::new();
            let trigger = signal.clone();
            runtime::spawn(async move {
                tokio::time::sleep(Duration::from_millis(300)).await;
                trigger.abort(ErrorValue::plain("stop"));
            });
            let aborted = client.call_tool("slow", json!({}), options(5000, Some(signal))).await.unwrap_err();
            // Recorded: SdkError REQUEST_TIMEOUT "Error: stop".
            assert_eq!((aborted.name.as_str(), aborted.sdk_code(), aborted.message.as_str()), ("SdkError", Some("REQUEST_TIMEOUT"), "Error: stop"));
            let timed_out = client.call_tool("slow", json!({}), options(200, None)).await.unwrap_err();
            assert_eq!((timed_out.name.as_str(), timed_out.sdk_code(), timed_out.message.as_str()), ("SdkError", Some("REQUEST_TIMEOUT"), "Request timed out"));
            let ping = client.ping(options(1000, None)).await.unwrap_err();
            assert_eq!(ping.sdk_code(), Some("METHOD_NOT_SUPPORTED_BY_PROTOCOL_VERSION"));
            assert_eq!(ping.message, "Method 'ping' is not supported by the negotiated protocol version (wire era 2026-07-28)");
            client.close().await
        }
    });
    outcome.unwrap();
    let lines = fixture.lines();
    let expected = [
        format!(r#"{{"jsonrpc":"2.0","id":"server-discover-probe-1","method":"server/discover","params":{{{META}}}}}"#),
        format!(r#"{{"jsonrpc":"2.0","id":"listen:0","method":"subscriptions/listen","params":{{{META},"notifications":{{"toolsListChanged":true}}}}}}"#),
        format!(r#"{{"method":"tools/list","jsonrpc":"2.0","id":0,"params":{{{META}}}}}"#),
        format!(r#"{{"method":"tools/call","params":{{"name":"add","arguments":{{"a":1,"b":2}},{META}}},"jsonrpc":"2.0","id":1}}"#),
        format!(r#"{{"method":"tools/call","params":{{"name":"slow","arguments":{{}},{META}}},"jsonrpc":"2.0","id":2}}"#),
        format!(r#"{{"jsonrpc":"2.0","method":"notifications/cancelled","params":{{"requestId":2,"reason":"Error: stop",{META}}}}}"#),
        format!(r#"{{"method":"tools/call","params":{{"name":"slow","arguments":{{}},{META}}},"jsonrpc":"2.0","id":3}}"#),
        format!(r#"{{"jsonrpc":"2.0","method":"notifications/cancelled","params":{{"requestId":3,"reason":"SdkError: Request timed out",{META}}}}}"#),
    ];
    let texts: Vec<&str> = lines.iter().map(|(_, text)| text.as_str()).collect();
    assert_eq!(texts, expected.iter().map(String::as_str).collect::<Vec<_>>());
    // The probe ran on its own process; the session on another.
    assert_ne!(lines[0].0, lines[1].0);
    assert!(lines[1..].iter().all(|(pid, _)| *pid == lines[1].0));
}

/// Codex mcp1: a response id is looked up as `Number(id)` (a text "1.5"
/// settles nothing and is reported), and a stdout frame past the 10 MiB cap
/// closes the transport instead of continuing the session.
#[test]
fn text_ids_match_only_their_number_and_overflow_closes() {
    let fixture = Fixture::new();
    let mut script = modern_fixture(None, false);
    script["calls"]["twin"] = json!({"wrongIdFirst": true, "result": text_result("right")["result"]});
    script["calls"]["flood"] = json!({"flood": true});
    let transport = stdio(&fixture, &script);
    let client = sdk_client();
    let reported: Arc<Mutex<Vec<String>>> = Arc::default();
    let sink = reported.clone();
    client.set_on_error(Arc::new(move |error| sink.lock().unwrap().push(error.message)));
    let outcome: Result<(), ErrorValue> = runtime::block_on({
        let client = client.clone();
        async move {
            client.connect(transport, Some(30000), None, None).await?;
            let twin = client.call_tool("twin", json!({}), options(5000, None)).await?;
            assert_eq!(twin["content"], json!([{"type": "text", "text": "right"}]));
            let started = std::time::Instant::now();
            let flooded = client.call_tool("flood", json!({}), options(20000, None)).await.unwrap_err();
            assert_eq!(flooded.sdk_code(), Some("CONNECTION_CLOSED"), "{flooded:?}");
            assert!(started.elapsed() < Duration::from_secs(10), "{:?}", started.elapsed());
            Ok(())
        }
    });
    outcome.unwrap();
    let reported = reported.lock().unwrap();
    assert!(reported.iter().any(|message| message.starts_with("Received a response for an unknown message ID: ") && message.contains("\"id\":\"0.5\"")), "{reported:?}");
    assert!(reported.iter().any(|message| message == "ReadBuffer exceeded maximum size of 10485760 bytes"), "{reported:?}");
}

/// trace/drive2.mjs against the legacy server (recorded l.log): the probe
/// answered -32601 falls back to `initialize`, pagination follows
/// `nextCursor`, and a JSON-RPC error surfaces as the recorded ProtocolError.
#[test]
fn legacy_session_writes_the_recorded_lines() {
    let fixture = Fixture::new();
    let transport = stdio(&fixture, &legacy_fixture());
    let client = sdk_client();
    let outcome: Result<(), ErrorValue> = runtime::block_on({
        let client = client.clone();
        async move {
            client.connect(transport, Some(30000), None, None).await?;
            assert_eq!(client.server_version(), Some(json!({"name": "legacy", "version": "2"})));
            assert_eq!(client.instructions().as_deref(), Some("legacy hint"));
            let tools = client.list_tools(options(60000, None)).await?;
            assert_eq!(tools["tools"], json!([{"name": "a", "inputSchema": {"type": "object"}}, {"name": "b", "inputSchema": {"type": "object"}}]));
            let error = client.call_tool("a", json!({}), options(60000, None)).await.unwrap_err();
            // Recorded: ProtocolError -32602 "bad args" {"x":1}.
            assert_eq!(error.name, "ProtocolError");
            assert_eq!(error.message, "bad args");
            assert_eq!(error.display(), "ProtocolError: bad args");
            client.ping(options(1000, None)).await?;
            client.close().await
        }
    });
    outcome.unwrap();
    let texts: Vec<String> = fixture.lines().into_iter().map(|(_, text)| text).collect();
    assert_eq!(
        texts,
        [
            format!(r#"{{"jsonrpc":"2.0","id":"server-discover-probe-1","method":"server/discover","params":{{{META}}}}}"#),
            r#"{"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"dsh-mcp-client","version":"0.0.1"}},"jsonrpc":"2.0","id":0}"#.to_owned(),
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#.to_owned(),
            r#"{"method":"tools/list","jsonrpc":"2.0","id":1}"#.to_owned(),
            r#"{"method":"tools/list","params":{"cursor":"p2"},"jsonrpc":"2.0","id":2}"#.to_owned(),
            r#"{"method":"tools/call","params":{"name":"a","arguments":{}},"jsonrpc":"2.0","id":3}"#.to_owned(),
            r#"{"method":"ping","jsonrpc":"2.0","id":4}"#.to_owned(),
        ]
    );
}

// ------------------------------------------------------- plugin scenarios

/// A recording agent; the registry reads its context (the host's root
/// context here) to run the tool pipeline's receiver-filtered events.
struct Log(Mutex<Vec<Value>>, Option<Context>);

impl AgentHandle for Log {
    fn id(&self) -> String {
        "agent-1".into()
    }
    fn header(&self) -> Value {
        Value::Null
    }
    fn cwd(&self) -> String {
        String::new()
    }
    fn context(&self) -> Context {
        self.1.clone().expect("a registry-driven call has a context")
    }
    fn append(&self, kind: &str, data: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        let mut events = self.0.lock().unwrap();
        events.push(json!({"type": kind, "data": data}));
        Ok(events.len() as u64 - 1)
    }
    fn messages(&self) -> Result<Vec<Value>, String> {
        Ok(Vec::new())
    }
    fn inject(&self, _: Value) -> Result<(), String> {
        Ok(())
    }
    fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
        self.0.lock().unwrap().get(seq as usize).cloned().map(Arc::new)
    }
    fn snapshot_events(&self, from: u64, _: Option<u64>) -> Vec<Arc<Value>> {
        self.0.lock().unwrap()[from as usize..].iter().cloned().map(Arc::new).collect()
    }
    fn status(&self) -> AgentStatusKind {
        AgentStatusKind::Idle
    }
}

struct Host {
    ctx: Context,
    _home: tempfile::TempDir,
}

fn package(name: &str) -> Arc<dyn Plugin> {
    super::plugin(name)
        .or_else(|| crate::plugins::core::plugin(name))
        .unwrap_or_else(|| panic!("no plugin {name}"))
}

fn host(packages: &[(&str, Value)]) -> Host {
    let home = tempfile::Builder::new().prefix("home-").tempdir_in(scratch()).unwrap();
    let ctx = Root::new(RootFacts {
        home: home.path().to_path_buf(),
        cwd: home.path().to_string_lossy().into_owned(),
        env: HashMap::new(),
        platform: if cfg!(target_os = "macos") { "darwin" } else { "linux" },
        resolve_package: Box::new(|_| None),
    });
    let host = Host { ctx, _home: home };
    for name in ["@deepseek-ai/dsh-system-prompt", "@deepseek-ai/dsh-tools"] {
        host.mount(name, json!({}));
    }
    for (name, config) in packages {
        host.mount(name, config.clone());
    }
    host
}

#[derive(Debug, PartialEq)]
struct Called {
    content: Value,
    is_error: bool,
}

impl Host {
    fn mount(&self, name: &str, config: Value) -> Arc<crate::plugin_host::Fiber> {
        let fiber = settled(self.ctx.plugin(package(name), config, Scope::default()).expect("plugin"));
        assert_eq!(fiber.state(), FiberState::Active, "{name}: {:?}", fiber.error());
        fiber
    }

    fn names(&self) -> Vec<String> {
        self.ctx.get::<Tools>("tools").unwrap().definitions().into_iter().map(|d| d.name).collect()
    }

    /// The `tool/result` event data of one call.
    fn result_data(&self, name: &str, arguments: Value) -> Value {
        let tools = self.ctx.get::<Tools>("tools").unwrap();
        let log = Arc::new(Log(Mutex::default(), Some(self.ctx.clone())));
        let agent: AgentRef = log.clone();
        let signal = crate::plugin_host::registries::never();
        let call = json!({"id": "c1", "name": name, "arguments": arguments.to_string()});
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(tools.execute(&agent, 1, 1, &[call], &signal)).unwrap();
        let events = log.0.lock().unwrap();
        events.iter().rev().find(|event| event["type"] == "tool/result").unwrap()["data"].clone()
    }

    fn call(&self, name: &str, arguments: Value) -> Called {
        let tools = self.ctx.get::<Tools>("tools").unwrap();
        let log = Arc::new(Log(Mutex::default(), Some(self.ctx.clone())));
        let agent: AgentRef = log.clone();
        let signal = crate::plugin_host::registries::never();
        let call = json!({"id": "c1", "name": name, "arguments": arguments.to_string()});
        // The registry runs on the caller's runtime; MCP I/O stays on its own thread.
        let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
        rt.block_on(tools.execute(&agent, 1, 1, &[call], &signal)).unwrap();
        let events = log.0.lock().unwrap();
        let result = events.iter().rev().find(|event| event["type"] == "tool/result").unwrap();
        Called {
            content: result["data"]["message"]["content"].clone(),
            is_error: result["data"]["message"]["isError"].as_bool().unwrap(),
        }
    }
}

/// The fiber once no activation pass holds it: a manager's worker thread
/// may be mid-pass when the test thread mounts.
fn settled(fiber: Arc<crate::plugin_host::Fiber>) -> Arc<crate::plugin_host::Fiber> {
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while matches!(fiber.state(), FiberState::Pending | FiberState::Loading) && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    fiber
}

fn text(called: &Called) -> &str {
    called.content[0]["text"].as_str().unwrap()
}

/// mcp-client.e2e.ts "fixture server — controlled scenarios".
#[test]
fn fixture_tools_register_and_execute_as_recorded() {
    let fixture = Fixture::new();
    let h = host(&[("@deepseek-ai/dsh-mcp-client", fixture.config("fixture", &modern_fixture(None, false), json!({})))]);
    let names = h.names();
    for raw in ["add", "greet", "fail", "image"] {
        assert!(names.contains(&format!("mcp__fixture__{raw}")), "{names:?}");
    }
    assert!(!names.contains(&"add".to_owned()));
    // Recorded with Node: publicToolName('fixture', 'admin.reset').
    assert_eq!(public_tool_name("fixture", "admin.reset"), "mcp__fixture__admin_reset_2d9bb2dfe9aa");
    assert!(names.contains(&"mcp__fixture__admin_reset_2d9bb2dfe9aa".to_owned()));

    assert_eq!(h.call("mcp__fixture__admin_reset_2d9bb2dfe9aa", json!({})), Called { content: json!([{"type": "text", "text": "reset done"}]), is_error: false });
    assert_eq!(h.call("mcp__fixture__add", json!({"a": 2, "b": 3})), Called { content: json!([{"type": "text", "text": "5"}]), is_error: false });
    assert_eq!(text(&h.call("mcp__fixture__greet", json!({"name": "World"}))), "Hello, World!");
    // mcp-client.spec.ts "maps isError to an error result via throw".
    let failed = h.call("mcp__fixture__fail", json!({}));
    assert_eq!(failed, Called { content: json!([{"type": "text", "text": "Error: Something went wrong"}]), is_error: true });
    // No attachment store is mounted: the image block is diagnosed in order.
    let image = h.call("mcp__fixture__image", json!({}));
    assert!(!image.is_error);
    assert_eq!(image.content[0], json!({"type": "text", "text": "Here is an image:"}));
    assert_eq!(image.content[2], json!({"type": "text", "text": "End of image."}));
    assert!(!image.content.to_string().contains("iVBORw0KGgo"));
}

/// mcp-resources: the three tools appear with the first provider, list and
/// read through the live connection, and render blobs as descriptions.
#[test]
fn resource_tools_follow_the_connected_server() {
    let fixture = Fixture::new();
    let h = host(&[("@deepseek-ai/dsh-mcp-resources", json!({}))]);
    assert!(!h.names().contains(&"read_mcp_resource".to_owned()));
    let client = h.mount("@deepseek-ai/dsh-mcp-client", fixture.config("docs", &modern_fixture(None, true), json!({})));
    let names = h.names();
    for tool in ["list_mcp_resources", "list_mcp_resource_templates", "read_mcp_resource"] {
        assert!(names.contains(&tool.to_owned()), "{names:?}");
    }
    let listed = h.call("list_mcp_resources", json!({"server": "docs"}));
    assert_eq!(
        text(&listed),
        r#"MCP server: docs
{"_meta":{"io.modelcontextprotocol/serverInfo":{"name":"fixture-server","version":"1.0.0"}},"ttlMs":0,"cacheScope":"private","resources":[{"name":"note","uri":"mem://note"}]}"#
    );
    let read = h.call("read_mcp_resource", json!({"server": "docs", "uri": "mem://note"}));
    assert!(text(&read).contains(r#""blob":"[binary resource: 8 base64 characters; available to programmatic callers]""#), "{}", text(&read));
    let missing = h.call("list_mcp_resources", json!({"server": "nope"}));
    assert_eq!(
        missing,
        Called {
            content: json!([{"type": "text", "text": "Error: invalid arguments: server: MCP resource server \"nope\" is unavailable in this agent's scope"}]),
            is_error: true,
        }
    );
    let invalid = h.call("read_mcp_resource", json!({"server": "docs"}));
    assert_eq!(text(&invalid), "Error: invalid arguments: missing required property \"uri\"");
    client.stop(&h.ctx);
    assert!(!h.names().contains(&"read_mcp_resource".to_owned()));
}

/// apply.spec.ts: a second instance cannot take a live serverName.
#[test]
fn server_names_are_unique_per_scope() {
    let fixture = Fixture::new();
    let script = legacy_fixture();
    let h = host(&[("@deepseek-ai/dsh-mcp-client", fixture.config("dup", &script, json!({})))]);
    let second = h.ctx.plugin(package("@deepseek-ai/dsh-mcp-client"), fixture.config("dup", &script, json!({})), Scope::default()).unwrap();
    assert_eq!(second.state(), FiberState::Failed);
    assert_eq!(
        second.error().unwrap(),
        "mcp-client: serverName \"dup\" is already in use by another mcp-client instance — pick a unique serverName in cordis.yml"
    );
}

/// failOnStartupError: a server that cannot start fails activation.
#[test]
fn startup_failure_fails_activation_only_when_configured() {
    let config = |fail: bool| {
        json!({"transport": "stdio", "serverName": "gone", "command": "/nonexistent/mcp-server", "failOnStartupError": fail, "reconnect": {"enabled": false}})
    };
    let h = host(&[]);
    let failing = h.ctx.plugin(package("@deepseek-ai/dsh-mcp-client"), config(true), Scope::default()).unwrap();
    assert_eq!(failing.state(), FiberState::Failed);
    assert_eq!(failing.error().unwrap(), "mcp-client(gone): initial connection or tool synchronization failed");
    let tolerant = h.ctx.plugin(package("@deepseek-ai/dsh-mcp-client"), config(false), Scope::default()).unwrap();
    assert_eq!(tolerant.state(), FiberState::Active);
}

/// reconnect.spec.ts: the crash tool's server exits after replying; the
/// supervisor restarts it and the tools come back.
#[test]
fn a_crashed_server_is_reconnected() {
    let fixture = Fixture::new();
    let config = fixture.config(
        "crashy",
        &modern_fixture(None, false),
        json!({"reconnect": {"initialDelayMs": 50, "maxDelayMs": 200, "maxAttempts": 3}}),
    );
    let h = host(&[("@deepseek-ai/dsh-mcp-client", config)]);
    assert_eq!(text(&h.call("mcp__crashy__crash", json!({}))), "crashing");
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let sessions: std::collections::BTreeSet<String> =
            fixture.lines().into_iter().filter(|(_, text)| text.contains("tools/list")).map(|(pid, _)| pid).collect();
        if sessions.len() >= 2 {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "no reconnect: {:?}", fixture.lines());
        std::thread::sleep(Duration::from_millis(50));
    }
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    loop {
        let called = h.call("mcp__crashy__add", json!({"a": 2, "b": 3}));
        if !called.is_error {
            assert_eq!(text(&called), "5");
            break;
        }
        assert!(std::time::Instant::now() < deadline, "{called:?}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

// ------------------------------------------------------------ mcp-manager

/// A manager `servers` entry for a fixture server (the manager adds the name).
fn entry(fixture: &Fixture, script: &Value) -> Value {
    let mut config = fixture.config("unused", script, json!({}));
    let object = config.as_object_mut().unwrap();
    for key in ["serverName", "failOnStartupError"] {
        object.remove(key);
    }
    config
}

/// Drive a borrowed future from the test thread (MCP I/O stays on its own thread).
fn wait<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(future)
}

fn manager(h: &Host) -> Arc<super::manager::McpServerManager> {
    h.ctx.get::<super::manager::McpServerManager>("mcpManager").unwrap()
}

fn wait_until(what: &str, mut ready: impl FnMut() -> bool) {
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    while !ready() {
        assert!(std::time::Instant::now() < deadline, "timed out waiting for {what}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

fn states(h: &Host) -> Vec<(String, bool, String)> {
    manager(h)
        .list()
        .into_iter()
        .map(|view| {
            let json = view.status.to_json();
            (view.name, view.configured, json["state"].as_str().unwrap().to_owned())
        })
        .collect()
}

/// manager.spec.ts: configured servers mount, list in order, settle, and
/// publish `mcp-manager/status`; a disabled entry stays listed.
#[test]
fn configured_servers_mount_and_report_status() {
    let fixture = Fixture::new();
    let script = legacy_fixture();
    let h = host(&[("@deepseek-ai/dsh-mcp-resources", json!({}))]);
    let seen: Arc<Mutex<Vec<(String, String)>>> = Arc::default();
    let sink = seen.clone();
    h.ctx
        .on::<super::manager::StatusChanged>(Arc::new(move |name: &str, status: &Value| {
            sink.lock().unwrap().push((name.to_owned(), status["state"].as_str().unwrap().to_owned()))
        }))
        .unwrap();
    let mut off = entry(&fixture, &script);
    off["enabled"] = json!(false);
    h.mount("@deepseek-ai/dsh-mcp-manager", json!({"servers": {"one": entry(&fixture, &script), "off": off}}));
    let pending = wait(manager(&h).when_settled(AbortSignal::new()));
    assert!(pending.is_empty(), "{pending:?}");
    wait_until("one connected", || states(&h).iter().any(|(name, _, state)| name == "one" && state == "connected"));
    assert_eq!(
        states(&h),
        [("one".to_owned(), true, "connected".to_owned()), ("off".to_owned(), true, "disabled".to_owned())]
    );
    assert!(h.names().contains(&"mcp__one__a".to_owned()), "{:?}", h.names());
    let seen = seen.lock().unwrap().clone();
    assert!(seen.contains(&("one".to_owned(), "connected".to_owned())), "{seen:?}");
    assert!(seen.contains(&("off".to_owned(), "disabled".to_owned())), "{seen:?}");
}

/// manager.spec.ts: restart rebuilds the instance; unknown names are refused.
#[test]
fn restart_rebuilds_and_refuses_unknown_names() {
    let fixture = Fixture::new();
    let h = host(&[]);
    h.mount("@deepseek-ai/dsh-mcp-manager", json!({"servers": {"srv": entry(&fixture, &legacy_fixture())}}));
    wait_until("srv connected", || states(&h).iter().any(|(_, _, state)| state == "connected"));
    let sessions = |fixture: &Fixture| {
        fixture.lines().into_iter().map(|(pid, _)| pid).collect::<std::collections::BTreeSet<_>>().len()
    };
    let before = sessions(&fixture);
    wait(manager(&h).restart("srv")).unwrap();
    wait_until("srv reconnected", || {
        sessions(&fixture) > before && states(&h).iter().any(|(_, _, state)| state == "connected")
    });
    assert!(h.names().contains(&"mcp__srv__a".to_owned()));
    assert_eq!(
        wait(manager(&h).restart("ghost")).unwrap_err(),
        "mcp-manager: unknown server \"ghost\" — it is neither configured nor registered"
    );
    let probe = wait(manager(&h).probe("srv", Default::default())).unwrap();
    assert_eq!(probe["ok"], json!(true), "{probe}");
    assert_eq!(probe["toolNames"], json!(["a", "b"]));
    assert_eq!(wait(manager(&h).probe("ghost", Default::default())).unwrap_err(), "mcp-manager: unknown server \"ghost\"");
}

/// manager.spec.ts: rows and registrations live for their plugin's lifetime;
/// taken names, an `enabled` field and invalid entries are refused.
#[test]
fn server_rows_register_for_their_lifetime() {
    let fixture = Fixture::new();
    let script = legacy_fixture();
    let h = host(&[]);
    h.mount("@deepseek-ai/dsh-mcp-manager", json!({"servers": {"base": entry(&fixture, &script)}}));
    let mut row = entry(&fixture, &script);
    row["serverName"] = json!("app");
    let fiber = h.mount("@deepseek-ai/dsh-mcp-manager/server", row.clone());
    wait_until("app connected", || states(&h).iter().any(|(name, configured, state)| name == "app" && *configured && state == "connected"));
    assert!(h.names().contains(&"mcp__app__a".to_owned()));

    let mut taken = row.clone();
    taken["serverName"] = json!("base");
    let refused = settled(h.ctx.plugin(package("@deepseek-ai/dsh-mcp-manager/server"), taken, Scope::default()).unwrap());
    assert_eq!(refused.error().unwrap(), "mcp-manager: server \"base\" is already configured or registered");
    let mut copied = row.clone();
    copied["serverName"] = json!("copy");
    copied["enabled"] = json!(false);
    let refused = settled(h.ctx.plugin(package("@deepseek-ai/dsh-mcp-manager/server"), copied, Scope::default()).unwrap());
    assert_eq!(refused.error().unwrap(), "$.enabled expected nullable but got false");

    let m = manager(&h);
    let echo = json!({"transport": "stdio", "command": "echo"});
    assert!(m.register(&h.ctx, "app", &echo).unwrap_err().contains("already configured or registered"));
    assert!(m.register(&h.ctx, "bare", &json!({"transport": "stdio"})).unwrap_err().contains("requires \"command\""));
    assert!(m.register(&h.ctx, "bad name", &echo).unwrap_err().contains("server name must match"));
    assert_eq!(
        m.register(&h.ctx, "web", &json!({"transport": "streamable-http", "url": "http://x", "command": "x"})).unwrap_err(),
        "servers.web: \"command\" is not a streamable-http field — remove it or set transport: stdio"
    );

    fiber.stop(&h.ctx);
    wait(h.ctx.root().settle());
    wait_until("app removed", || !states(&h).iter().any(|(name, _, _)| name == "app"));
    wait_until("app tools removed", || !h.names().contains(&"mcp__app__a".to_owned()));
}

/// Run `work` on its own thread and fail (instead of hanging) when it has
/// not finished within `secs`.
fn bounded(what: &str, secs: u64, work: impl FnOnce() + Send + 'static) {
    let (done, finished) = std::sync::mpsc::channel();
    // A named thread: the host-thread check refuses host work on unnamed ones.
    std::thread::Builder::new()
        .name(format!("bounded {what}"))
        .spawn(move || {
            work();
            let _ = done.send(());
        })
        .unwrap();
    assert!(finished.recv_timeout(Duration::from_secs(secs)).is_ok(), "{what} did not complete (cleanup waits on itself)");
}

/// spine3 lifecycle finding: unloading a registered server row while the
/// manager stays active completes. The row's disposer awaits the
/// reconciliation that unmounts its instance; that unmount must settle only
/// the instance's own subtree, never the root's pending disposers (which
/// include the row's own).
#[test]
fn unloading_a_server_row_does_not_wait_on_itself() {
    let fixture = Fixture::new();
    let script = legacy_fixture();
    let h = host(&[]);
    h.mount("@deepseek-ai/dsh-mcp-manager", json!({}));
    let mut row = entry(&fixture, &script);
    row["serverName"] = json!("app");
    let fiber = h.mount("@deepseek-ai/dsh-mcp-manager/server", row);
    wait_until("app connected", || states(&h).iter().any(|(name, _, state)| name == "app" && state == "connected"));
    let ctx = h.ctx.clone();
    bounded("unloading the row", 20, move || {
        wait(fiber.stop_and_settle(&ctx));
        wait(ctx.root().settle());
    });
    assert!(states(&h).iter().all(|(name, _, _)| name != "app"), "{:?}", states(&h));
    assert!(!h.names().iter().any(|name| name.starts_with("mcp__app__")), "{:?}", h.names());
    let mut again = entry(&fixture, &script);
    again["serverName"] = json!("next");
    h.mount("@deepseek-ai/dsh-mcp-manager/server", again);
    wait_until("the manager still serves", || states(&h).iter().any(|(name, _, state)| name == "next" && state == "connected"));
}

/// manager.spec.ts: disposal unwinds every instance and its tools, then
/// refuses operations.
#[test]
fn disposal_unwinds_instances_and_refuses_operations() {
    let fixture = Fixture::new();
    let h = host(&[]);
    let fiber = h.mount("@deepseek-ai/dsh-mcp-manager", json!({"servers": {"one": entry(&fixture, &legacy_fixture())}}));
    wait_until("one connected", || states(&h).iter().any(|(_, _, state)| state == "connected"));
    let m = manager(&h);
    // Codex mcp2: stopped from inside a current-thread runtime, as a host
    // disposes its plugins, the teardown must not wait on cleanup queued on
    // that same runtime.
    let ctx = h.ctx.clone();
    bounded("manager disposal on a current-thread runtime", 30, move || {
        tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async move {
            fiber.stop(&ctx);
            ctx.root().settle().await;
        });
    });
    assert!(!h.names().iter().any(|name| name.starts_with("mcp__one__")), "{:?}", h.names());
    assert!(wait(m.restart("one")).unwrap_err().contains("disposed"));
    assert!(m.register(&h.ctx, "late", &json!({"transport": "stdio", "command": "echo"})).unwrap_err().contains("the manager is disposed"));
}

/// entry.ts: `ServerEntrySchema` outputs and errors recorded under Node
/// (trace/entry.mts).
#[test]
fn server_entries_resolve_with_their_defaults() {
    let resolve = super::manager::resolve_entry;
    let path = ["servers".to_owned(), "s".to_owned()];
    assert_eq!(
        resolve(&json!({"transport": "stdio", "command": "x"}), &[]).unwrap().to_string(),
        r#"{"transport":"stdio","command":"x","args":[],"env":{},"cwd":"","url":"","headers":{},"enabled":true,"startupTimeoutMs":30000,"toolLoading":"eager"}"#
    );
    let full = json!({"transport": "stdio", "closeTimeoutMs": 5, "toolCallTimeoutMs": 7, "reconnect": {"enabled": false}, "oauth": {"clientId": "c"}});
    assert_eq!(
        resolve(&full, &[]).unwrap().to_string(),
        r#"{"oauth":{"clientId":"c"},"transport":"stdio","command":"","args":[],"env":{},"cwd":"","url":"","headers":{},"enabled":true,"toolCallTimeoutMs":7,"startupTimeoutMs":30000,"closeTimeoutMs":5,"reconnect":{"enabled":false},"toolLoading":"eager"}"#
    );
    let errors = [
        (json!({"transport": "sse"}), r#"$.servers.s.transport expected "stdio" | "streamable-http" but got "sse""#),
        (json!({"transport": "stdio", "startupTimeoutMs": 0}), "$.servers.s.startupTimeoutMs expected number >= 1 but got 0"),
        (json!({}), "$.servers.s.transport missing required value"),
        (json!({"transport": "stdio", "toolLoading": "lazy"}), r#"$.servers.s.toolLoading expected "eager" | "on-demand" but got "lazy""#),
        (json!({"transport": "stdio", "args": [1]}), "$.servers.s.args[0] expected string but got 1"),
        (json!({"transport": "stdio", "enabled": "yes"}), "$.servers.s.enabled expected boolean but got yes"),
    ];
    for (input, message) in errors {
        assert_eq!(resolve(&input, &path).unwrap_err(), message, "{input}");
    }
}

/// Known difference (ask 23). In the original each fiber's activation is its
/// own promise (vendor/cordis fiber.ts `_reload`), so a plugin mounted while
/// an mcp-client row waits for its first attempt activates at once. Here the
/// row's `apply` blocks inside the host's activation pass, and a plugin
/// mounted from another thread meanwhile stays Pending until that pass ends.
#[test]
#[ignore = "spine ask 23"]
fn other_plugins_activate_while_a_client_waits_for_its_first_attempt() {
    let h = host(&[]);
    let silent = json!({
        "transport": "stdio", "serverName": "silent", "command": "/bin/sleep", "args": ["10"],
        "startupTimeoutMs": 3000, "failOnStartupError": false, "reconnect": {"enabled": false},
    });
    let ctx = h.ctx.clone();
    let waiting = std::thread::spawn(move || {
        ctx.plugin(package("@deepseek-ai/dsh-mcp-client"), silent, Scope::default()).unwrap().state()
    });
    std::thread::sleep(Duration::from_millis(500));
    let started = std::time::Instant::now();
    let other = h.ctx.plugin(package("@deepseek-ai/dsh-mcp-resources"), json!({}), Scope::default()).unwrap();
    assert_eq!(other.state(), FiberState::Active, "pending for {:?}", started.elapsed());
    assert_eq!(waiting.join().unwrap(), FiberState::Active);
}

// ------------------------------------------------------------ wire shapes

/// Codex mcp1: method-specific result shapes as the pinned Zod schemas
/// check them, in both eras.
#[test]
fn results_are_checked_against_their_method_shapes() {
    use super::wire::client::decode_result;
    let info = json!({"name": "s", "version": "1"});
    let ok = |method: &str, raw: Value, modern: bool| decode_result(method, raw, modern);
    assert!(ok("initialize", json!({"protocolVersion": "2025-11-25", "capabilities": {}, "serverInfo": info}), false).is_ok());
    let bare = ok("initialize", json!({"protocolVersion": "2025-11-25"}), false).unwrap_err();
    assert_eq!((bare.sdk_code(), bare.message.as_str()), (Some("INVALID_RESULT"), "Invalid result for initialize: capabilities: Invalid input"));
    assert!(ok("initialize", json!({"protocolVersion": "2025-11-25", "capabilities": {"tools": {"listChanged": "yes"}}, "serverInfo": info}), false).is_err());
    assert!(ok("initialize", json!({"protocolVersion": "2025-11-25", "capabilities": {}, "serverInfo": {"name": "s"}}), false).is_err());
    let tool = |schema: Value| json!({"tools": [{"name": "t", "inputSchema": schema}]});
    assert!(ok("tools/list", tool(json!({"type": "object"})), false).is_ok());
    assert_eq!(ok("tools/list", tool(json!({})), false).unwrap_err().message, "Invalid result for tools/list: tools.0.inputSchema.type: Invalid input");
    let modern_list = |mut list: Value| {
        list["resultType"] = json!("complete");
        list
    };
    assert!(ok("tools/list", modern_list(tool(json!({}))), true).is_err());
    assert_eq!(ok("tools/list", modern_list(tool(json!({"type": "object"}))), true).unwrap_err().message, "Invalid result for tools/list: ttlMs: Invalid input");
    let mut cached = modern_list(tool(json!({"type": "object"})));
    cached["ttlMs"] = json!(0);
    cached["cacheScope"] = json!("private");
    assert!(ok("tools/list", cached, true).is_ok());
    assert_eq!(ok("resources/read", json!({"contents": [{"uri": "a"}]}), false).unwrap_err().message, "Invalid result for resources/read: contents.0: Invalid input");
    assert!(ok("resources/read", json!({"contents": [{"uri": "a", "text": "x"}]}), false).is_ok());
    assert!(ok("resources/read", json!({"contents": [{"uri": "a", "blob": "aGk="}]}), false).is_ok());
    assert!(ok("tools/call", json!({"content": [{"type": "text"}]}), false).is_err());
    assert!(ok("tools/call", json!({"content": [], "structuredContent": 5}), false).is_err());
    assert!(ok("tools/call", json!({"content": [], "structuredContent": 5, "resultType": "complete"}), true).is_ok());
    // Codex mcp2: the modern schema requires `content`; the legacy era keeps its default.
    assert_eq!(ok("tools/call", json!({"resultType": "complete"}), true).unwrap_err().message, "Invalid result for tools/call: content: Invalid input");
    assert_eq!(ok("tools/call", json!({}), false).unwrap()["content"], json!([]));
    // Annotations on content blocks, `lastModified` as zod's ISO datetime with offset.
    let annotated = |annotations: Value| json!({"content": [{"type": "text", "text": "x", "annotations": annotations}]});
    assert!(ok("tools/call", annotated(json!({"priority": 0.5, "lastModified": "2026-01-01T00:00:00.123+09:00"})), false).is_ok());
    assert!(ok("tools/call", annotated(json!({"priority": 2})), false).is_err());
    assert!(ok("tools/call", annotated(json!({"audience": ["robot"]})), false).is_err());
    assert!(ok("tools/call", annotated(json!({"lastModified": "2026-02-31T00:00:00Z"})), false).is_err());
    assert!(ok("tools/call", annotated(json!({"lastModified": "yesterday"})), false).is_err());
    // `atob` acceptance (recorded with Node).
    let image = |data: &str| json!({"content": [{"type": "image", "data": data, "mimeType": "image/png"}]});
    for (data, accepted) in [("YQ==", true), ("YQ", true), (" Y Q = = ", true), ("YQ=", false), ("YQ===", false), ("Y", false), ("YQ=a", false)] {
        assert_eq!(ok("tools/call", image(data), false).is_ok(), accepted, "{data:?}");
    }
}

/// Codex mcp1: the installed eventsource-parser drops an empty event type
/// and resets the id with every dispatch.
#[test]
fn sse_events_dispatch_as_eventsource_parser_does() {
    use super::wire::http::{SseEvent, SseParser};
    let mut parser = SseParser::default();
    let (events, _) = parser.feed("event:\ndata: a\nid: 7\n\ndata: b\n\nid: x\0y\ndata: c\n\n");
    assert_eq!(
        events,
        vec![
            SseEvent { event: None, data: "a".into(), id: Some("7".into()) },
            SseEvent { event: None, data: "b".into(), id: None },
            SseEvent { event: None, data: "c".into(), id: None },
        ]
    );
}

/// Codex mcp1: an output schema the validator subset cannot enforce is
/// refused, never passed unchecked.
#[test]
fn output_schemas_outside_the_subset_are_refused() {
    use super::client::schema_check::compile;
    assert!(compile(&json!({"type": "object", "properties": {"if": {"type": "string"}}})).is_ok());
    assert_eq!(
        compile(&json!({"type": "object", "unevaluatedProperties": false})).err().unwrap(),
        "keyword \"unevaluatedProperties\" is not supported by this runtime's validator"
    );
    assert!(compile(&json!({"properties": {"a": {"if": {}, "then": {}}}})).is_err());
    assert!(compile(&json!({"$schema": "http://json-schema.org/draft-07/schema#"})).is_ok());
    assert_eq!(
        compile(&json!({"$schema": "urn:x"})).err().unwrap(),
        "JSON Schema declares an unsupported dialect (\"$schema\": \"urn:x\"). The default validator supports JSON Schema 2020-12, 2019-09, draft-07, and draft-06; pass a pre-configured Ajv instance to AjvJsonSchemaValidator(ajv) to validate other dialects."
    );
    let mut deep = json!({"type": "string"});
    for _ in 0..70 {
        deep = json!({"properties": {"a": deep}});
    }
    assert!(compile(&deep).is_err());
    let cyclic = compile(&json!({"$ref": "#"})).unwrap();
    assert!(cyclic.check(&json!(1)).is_some());
    // Codex mcp2: formats as ajv-formats' full mode checks them.
    let date = compile(&json!({"type": "string", "format": "date"})).unwrap();
    assert!(date.check(&json!("2024-02-29")).is_none());
    assert_eq!(date.check(&json!("2026-02-31")).unwrap(), "data must match format \"date\"");
    let host = compile(&json!({"type": "string", "format": "hostname"})).unwrap();
    assert!(host.check(&json!("api.example.com.")).is_none());
    assert!(host.check(&json!("-bad.example")).is_some());
    assert!(host.check(&json!("a".repeat(254))).is_some());
    let stamp = compile(&json!({"type": "string", "format": "date-time"})).unwrap();
    assert!(stamp.check(&json!("2026-01-01T23:59:60Z")).is_none());
    assert!(stamp.check(&json!("2026-01-01T10:00:00")).is_some());
    let int32 = compile(&json!({"type": "number", "format": "int32"})).unwrap();
    assert!(int32.check(&json!(2147483648.0)).is_some());
    // JavaScript patterns: lookahead works; an uncompilable key refuses the schema.
    let ahead = compile(&json!({"type": "object", "patternProperties": {"^(?!x)": {"type": "number"}}})).unwrap();
    assert!(ahead.check(&json!({"a": "text"})).is_some());
    assert!(ahead.check(&json!({"xa": "text"})).is_none());
    assert!(compile(&json!({"patternProperties": {"(": {}}})).is_err());
}

/// Codex mcp1 (ask 24): a handler registered for one agent's scope answers
/// every other agent as an unknown tool.
#[test]
fn scoped_handlers_refuse_other_agents() {
    use super::client::status::{Allowed, ScopedHandler};
    use crate::plugin_host::registries::tools::{ToolHandler, ToolInvocation, ToolOutcome};
    struct Echo;
    impl ToolHandler for Echo {
        fn execute(&self, _call: ToolInvocation) -> crate::plugin_host::BoxFuture<'static, ToolOutcome> {
            Box::pin(async { ToolOutcome { content: vec![json!({"type": "text", "text": "ran"})], is_error: false, ..ToolOutcome::default() } })
        }
    }
    let run = |handler: &ScopedHandler| {
        let agent: AgentRef = Arc::new(Log(Mutex::default(), None));
        let call = ToolInvocation {
            agent,
            turn: 1,
            step: 1,
            call_id: "c".into(),
            name: "mcp__s__t".into(),
            arguments: json!({}),
            call_seq: 0,
            signal: crate::plugin_host::registries::never(),
        };
        wait(handler.execute(call)).content
    };
    let mine = ScopedHandler::new(Arc::new(Echo), Allowed::Agent("agent-1".into()));
    assert_eq!(run(&mine), json!([{"type": "text", "text": "ran"}]).as_array().unwrap().clone());
    let theirs = ScopedHandler::new(Arc::new(Echo), Allowed::Agent("agent-2".into()));
    assert_eq!(run(&theirs), json!([{"type": "text", "text": "Error: unknown tool \"mcp__s__t\""}]).as_array().unwrap().clone());
    let holders: Arc<Mutex<Vec<String>>> = Arc::default();
    let loaded = ScopedHandler::new(Arc::new(Echo), Allowed::Agents(holders.clone()));
    assert_eq!(run(&loaded)[0]["text"], "Error: unknown tool \"mcp__s__t\"");
    holders.lock().unwrap().push("agent-1".into());
    assert_eq!(run(&loaded)[0]["text"], "ran");
}

/// Codex mcp1: OAuth is refused at the one transport factory, so the
/// manager's probe cannot report a configuration the runtime cannot mount.
#[test]
fn oauth_is_refused_by_every_entry_point() {
    let h = host(&[]);
    h.mount("@deepseek-ai/dsh-mcp-manager", json!({"servers": {"web": {"transport": "streamable-http", "url": "http://127.0.0.1:9/mcp", "oauth": {}, "enabled": false}}}));
    let probed = wait(manager(&h).probe("web", super::client::probe::ProbeOptions::default()));
    let result = probed.unwrap();
    assert_eq!(result["ok"], false, "{result}");
    assert!(result["message"].as_str().unwrap().contains("MCP OAuth is not supported by this runtime"), "{result}");
}

/// A minimal Streamable HTTP server (raw HTTP/1.1 on loopback): discover
/// answers modern, `tools/call` opens an SSE stream that never answers.
/// Records each POSTed method and whether the SSE stream's peer hung up.
struct HttpFixture {
    url: String,
    posted: Arc<Mutex<Vec<String>>>,
    hung_up: Arc<std::sync::atomic::AtomicBool>,
}

fn http_fixture() -> HttpFixture {
    use std::io::Read;
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/mcp", listener.local_addr().unwrap());
    let posted: Arc<Mutex<Vec<String>>> = Arc::default();
    let hung_up = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let (record, flag) = (posted.clone(), hung_up.clone());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { return };
            let (record, flag) = (record.clone(), flag.clone());
            std::thread::spawn(move || loop {
                let mut head = Vec::new();
                let mut byte = [0u8; 1];
                while !head.ends_with(b"\r\n\r\n") {
                    match stream.read(&mut byte) {
                        Ok(1) => head.push(byte[0]),
                        _ => return,
                    }
                }
                let head = String::from_utf8_lossy(&head).to_lowercase();
                let length = head
                    .lines()
                    .find_map(|line| line.strip_prefix("content-length:"))
                    .map_or(0, |value| value.trim().parse::<usize>().unwrap());
                let mut body = vec![0u8; length];
                stream.read_exact(&mut body).unwrap();
                let message: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                let method = message["method"].as_str().unwrap_or_default().to_owned();
                record.lock().unwrap().push(method.clone());
                let json_reply = |result: Value| {
                    let text = json!({"jsonrpc": "2.0", "id": message["id"], "result": result}).to_string();
                    format!("HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{text}", text.len())
                };
                match method.as_str() {
                    "server/discover" => {
                        let reply = json_reply(json!({"supportedVersions": ["2026-07-28"], "capabilities": {"tools": {}}, "resultType": "complete", "ttlMs": 0, "cacheScope": "private"}));
                        let _ = stream.write_all(reply.as_bytes());
                    }
                    "tools/call" => {
                        if message["params"]["name"] == "stall" {
                            // JSON headers, then a body that never completes.
                            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: 100\r\n\r\n{\"jsonrpc\"");
                        } else {
                            let _ = stream.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/event-stream\r\nconnection: close\r\n\r\n: open\n\n");
                        }
                        let _ = stream.flush();
                        // The client aborting this request closes the socket.
                        let mut rest = [0u8; 64];
                        loop {
                            match stream.read(&mut rest) {
                                Ok(0) | Err(_) => break,
                                Ok(_) => {}
                            }
                        }
                        flag.store(true, std::sync::atomic::Ordering::SeqCst);
                        return;
                    }
                    _ => {
                        let _ = stream.write_all(b"HTTP/1.1 202 Accepted\r\ncontent-length: 0\r\n\r\n");
                    }
                }
            });
        }
    });
    HttpFixture { url, posted, hung_up }
}

/// Codex mcp2: the abort also covers reading the body of a response whose
/// headers already arrived (fetch's signal does).
#[test]
fn modern_http_cancellation_covers_the_response_body() {
    let fixture = http_fixture();
    let transport = super::wire::http::HttpTransport::new(&fixture.url, Vec::new(), None).unwrap();
    let client = sdk_client();
    let outcome: Result<(), ErrorValue> = runtime::block_on({
        let client = client.clone();
        async move {
            client.connect(transport, Some(10000), None, None).await?;
            let timed_out = client.call_tool("stall", json!({}), options(300, None)).await.unwrap_err();
            assert_eq!(timed_out.message, "Request timed out");
            Ok(())
        }
    });
    outcome.unwrap();
    wait_until("the stalled body's connection to close", || fixture.hung_up.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(*fixture.posted.lock().unwrap(), ["server/discover", "tools/call"]);
}

/// Codex mcp1: a modern HTTP request is cancelled by aborting its own
/// exchange (SDK 2.2.0 `requestAbort`), never by `notifications/cancelled`.
#[test]
fn modern_http_cancellation_aborts_the_request_stream() {
    let fixture = http_fixture();
    let transport = super::wire::http::HttpTransport::new(&fixture.url, Vec::new(), None).unwrap();
    let client = sdk_client();
    let outcome: Result<(), ErrorValue> = runtime::block_on({
        let client = client.clone();
        async move {
            client.connect(transport, Some(10000), None, None).await?;
            let timed_out = client.call_tool("slow", json!({}), options(300, None)).await.unwrap_err();
            assert_eq!(timed_out.message, "Request timed out");
            tokio::time::sleep(Duration::from_millis(500)).await;
            Ok(())
        }
    });
    outcome.unwrap();
    wait_until("the SSE stream to close", || fixture.hung_up.load(std::sync::atomic::Ordering::SeqCst));
    assert_eq!(*fixture.posted.lock().unwrap(), ["server/discover", "tools/call"]);
}

const LADDER_CHILD: &str = "DSH_MCP_LADDER_PIDFILE";

/// The process side of `a_host_exit_still_ends_a_closing_child`: start a
/// child that ignores both stdin closure and SIGTERM, begin `close()` and
/// drop its future (a cleanup deadline), then exit the process at once.
#[test]
fn ladder_child_process() {
    let Ok(pidfile) = std::env::var(LADDER_CHILD) else { return };
    let script = format!("trap '' TERM; echo $$ > '{pidfile}.tmp'; mv '{pidfile}.tmp' '{pidfile}'; while :; do sleep 1; done");
    let transport = StdioTransport::new(StdioParams {
        command: "/bin/sh".into(),
        args: vec!["-c".into(), script],
        env: default_environment(),
        cwd: String::new(),
        stderr_ignore: true,
    });
    let (events, _receiver) = tokio::sync::mpsc::unbounded_channel();
    {
        use super::wire::transport::Transport;
        runtime::block_on(transport.start(events)).unwrap();
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !std::path::Path::new(&pidfile).exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
        drop(transport.close());
    }
    std::process::exit(0);
}

/// Codex mcp2: a host process that exits while a close ladder is still in
/// its grace period still ends the child (the SDK keeps the child referenced
/// until its ladder finishes).
#[test]
fn a_host_exit_still_ends_a_closing_child() {
    let dir = tempfile::Builder::new().prefix("ladder-").tempdir_in(scratch()).unwrap();
    let pidfile = dir.path().join("child.pid");
    let status = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "plugins::mcp::tests::ladder_child_process", "--nocapture", "--test-threads=1", "-q"])
        .env(LADDER_CHILD, &pidfile)
        .stdout(std::process::Stdio::null())
        .status()
        .unwrap();
    assert!(status.success(), "{status:?}");
    let pid: i32 = std::fs::read_to_string(&pidfile).unwrap().trim().parse().unwrap();
    let alive = || unsafe { libc::kill(pid, 0) == 0 };
    let deadline = std::time::Instant::now() + Duration::from_secs(10);
    while alive() && std::time::Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    let survived = alive();
    if survived {
        unsafe { libc::kill(pid, libc::SIGKILL) };
    }
    assert!(!survived, "the child ignoring SIGTERM outlived the host");
}

/// Codex mcp2: SEP-2243 declarations as the SDK scans them, and the
/// `Mcp-Param-*` headers a modern call mirrors.
#[test]
fn mcp_header_declarations_scan_and_mirror() {
    use super::wire::param_headers::{build_headers, scan, Declaration};
    let schema = json!({"type": "object", "properties": {
        "region": {"type": "string", "x-mcp-header": "Region"},
        "x-mcp-header": {"type": "string"},
        "count": {"type": "integer", "x-mcp-header": "Count"},
    }});
    let found = scan(&schema).unwrap();
    assert_eq!(found, vec![
        Declaration { path: vec!["region".into()], header_name: "Region".into() },
        Declaration { path: vec!["count".into()], header_name: "Count".into() },
    ]);
    assert_eq!(
        build_headers(&found, &json!({"region": "eu west", "count": 3, "x-mcp-header": "v"})),
        vec![("Mcp-Param-Region".into(), "eu west".into()), ("Mcp-Param-Count".into(), "3".into())]
    );
    assert_eq!(build_headers(&found, &json!({"region": " lead"}))[0].1, "=?base64?IGxlYWQ=?=");
    assert_eq!(
        scan(&json!({"type": "object", "properties": {"a": {"type": "array", "items": {"type": "string", "x-mcp-header": "A"}}}})).unwrap_err(),
        "a.<items>: x-mcp-header is only permitted on properties statically reachable via a chain of 'properties' keys (not under items, additionalProperties, oneOf/anyOf/allOf/not, if/then/else, or $ref)"
    );
    assert_eq!(
        scan(&json!({"properties": {"a": {"type": "string", "x-mcp-header": "A"}, "b": {"type": "string", "x-mcp-header": "a"}}})).unwrap_err(),
        "x-mcp-header 'a' is not case-insensitively unique (also declared as 'A')"
    );
}

/// Codex mcp2: aborting the caller's signal after the acknowledgement still
/// tears the subscription down (`notifications/cancelled`).
#[test]
fn a_late_abort_closes_an_open_subscription() {
    let fixture = Fixture::new();
    let transport = stdio(&fixture, &modern_fixture(None, false));
    let client = sdk_client();
    let outcome: Result<(), ErrorValue> = runtime::block_on({
        let client = client.clone();
        async move {
            client.connect(transport, Some(30000), None, None).await?;
            let signal = AbortSignal::new();
            let honored = client.listen(json!({"toolsListChanged": true}), Some(5000), Some(signal.clone())).await?;
            assert_eq!(honored, json!({"toolsListChanged": true}));
            signal.abort(ErrorValue::plain("later"));
            tokio::time::sleep(Duration::from_millis(300)).await;
            client.close().await
        }
    });
    outcome.unwrap();
    let lines = fixture.lines();
    assert!(
        lines.iter().any(|(_, line)| line.contains("notifications/cancelled") && line.contains("\"requestId\":\"listen:1\"")),
        "{lines:?}"
    );
}

/// Codex B12 (ask 4): the MCP tool boundary keeps the canonical value for
/// programmatic callers and the failure identity (`{ name, code }`); the
/// registry persists only the identity.
#[test]
fn tool_outcomes_carry_the_canonical_value_and_failure_identity() {
    use super::client::tools::{CallFn, McpToolHandler};
    use crate::plugin_host::registries::tools::{ToolErrorInfo, ToolHandler, ToolInvocation};
    let answer = |result: Value| -> CallFn { Arc::new(move |_, _| { let result = result.clone(); Box::pin(async move { Ok(result) }) }) };
    let invoke = |handler: &McpToolHandler| {
        let agent: AgentRef = Arc::new(Log(Mutex::default(), None));
        wait(handler.execute(ToolInvocation {
            agent,
            turn: 1,
            step: 1,
            call_id: "c".into(),
            name: "mcp__s__t".into(),
            arguments: json!({}),
            call_seq: 0,
            signal: crate::plugin_host::registries::never(),
        }))
    };
    let ok = invoke(&McpToolHandler {
        raw_name: "t".into(),
        task_required: false,
        call: answer(json!({"content": [{"type": "text", "text": "hi"}], "structuredContent": [1, 2]})),
    });
    assert!(!ok.is_error);
    assert_eq!(ok.content, vec![json!({"type": "text", "text": "hi"})]);
    assert_eq!(ok.value, Some(json!({"content": [{"type": "text", "text": "hi"}], "structuredContent": [1, 2]})));
    let failed = invoke(&McpToolHandler {
        raw_name: "t".into(),
        task_required: false,
        call: answer(json!({"content": [{"type": "text", "text": "boom"}], "isError": true})),
    });
    assert_eq!(failed.content, vec![json!({"type": "text", "text": "Error: boom"})]);
    let error = failed.error.unwrap();
    assert_eq!(error.message, "boom");
    assert_eq!(error.info, Some(ToolErrorInfo { name: "McpToolError".into(), code: "MCP_TOOL_ERROR".into(), reason: None }));
    assert!(failed.value.is_none());

    // Through the registry: `tool/result` persists `error` (the identity) only.
    let fixture = Fixture::new();
    let h = host(&[("@deepseek-ai/dsh-mcp-resources", json!({}))]);
    h.mount("@deepseek-ai/dsh-mcp-client", fixture.config("docs", &modern_fixture(None, true), json!({})));
    let data = h.result_data("list_mcp_resources", json!({}));
    assert_eq!(data["error"], json!({"name": "ToolArgsError", "code": "INVALID_ARGS"}));
    assert!(data.get("value").is_none());
    let data = h.result_data("mcp__docs__fail", json!({}));
    assert_eq!(data["error"], json!({"name": "McpToolError", "code": "MCP_TOOL_ERROR"}));
}

// ------------------------------------------------------- manager S6 slice

/// Session generations a fixture served (one `initialize` each).
fn sessions(fixture: &Fixture) -> usize {
    fixture.lines().iter().filter(|(_, line)| line.contains("\"method\":\"initialize\"")).count()
}

fn state_of(h: &Host, server: &str) -> Option<String> {
    states(h).into_iter().find(|(name, _, _)| name == server).map(|(_, _, state)| state)
}

/// manager.spec.ts "rebuilds an instance when its entry changes and leaves an
/// unchanged sibling alone", "disable unmounts the instance and keeps the
/// entry listed; re-enable remounts it", "deleting the entry unmounts the
/// instance and drops it from the list", "refuses a settings entry that takes
/// a registered name": a changed `servers` value through `reconfigure`.
#[test]
fn changed_servers_reconcile_only_what_changed() {
    let (one, two) = (Fixture::new(), Fixture::new());
    let script = legacy_fixture();
    let h = host(&[]);
    let alpha = entry(&one, &script);
    let beta = entry(&two, &script);
    h.mount("@deepseek-ai/dsh-mcp-manager", json!({"servers": {"alpha": alpha, "beta": beta}}));
    wait_until("both connected", || state_of(&h, "alpha").as_deref() == Some("connected") && state_of(&h, "beta").as_deref() == Some("connected"));
    let (alpha_before, beta_before) = (sessions(&one), sessions(&two));
    let m = manager(&h);

    let mut changed = alpha.clone();
    changed["toolCallTimeoutMs"] = json!(5000);
    m.reconfigure(&json!({"alpha": changed, "beta": beta})).unwrap();
    wait_until("alpha rebuilt", || sessions(&one) == alpha_before + 1 && state_of(&h, "alpha").as_deref() == Some("connected"));
    assert_eq!(sessions(&two), beta_before, "the unchanged sibling was rebuilt");

    let mut disabled = changed.clone();
    disabled["enabled"] = json!(false);
    m.reconfigure(&json!({"alpha": disabled, "beta": beta})).unwrap();
    wait_until("alpha disabled", || state_of(&h, "alpha").as_deref() == Some("disabled"));
    wait_until("alpha tools removed", || !h.names().iter().any(|name| name.starts_with("mcp__alpha__")));
    assert!(states(&h).iter().any(|(name, configured, _)| name == "alpha" && *configured));
    m.reconfigure(&json!({"alpha": changed, "beta": beta})).unwrap();
    wait_until("alpha re-enabled", || state_of(&h, "alpha").as_deref() == Some("connected"));

    m.reconfigure(&json!({"beta": beta})).unwrap();
    wait_until("alpha dropped", || state_of(&h, "alpha").is_none());
    wait_until("alpha tools gone", || !h.names().iter().any(|name| name.starts_with("mcp__alpha__")));

    m.register(&h.ctx, "app", &json!({"transport": "stdio", "command": "echo"})).unwrap();
    assert_eq!(
        m.reconfigure(&json!({"beta": beta, "app": beta})).unwrap_err(),
        "servers.app: a plugin already registers this server name \u{2014} rename the entry key"
    );
    assert!(state_of(&h, "beta").is_some());
    assert_eq!(m.reconfigure(&json!(["x"])).unwrap_err(), "$.servers expected object but got x");
}

/// manager.spec.ts "restarts and probes a registered server through its
/// Remote operations": `restart` and `probe` over the service bridge.
#[test]
fn restart_and_probe_are_remote_operations() {
    let fixture = Fixture::new();
    let script = legacy_fixture();
    let h = host(&[]);
    h.mount("@deepseek-ai/dsh-mcp-manager", json!({}));
    let mut row = entry(&fixture, &script);
    row["serverName"] = json!("app");
    h.mount("@deepseek-ai/dsh-mcp-manager/server", row);
    wait_until("app connected", || state_of(&h, "app").as_deref() == Some("connected"));
    let bridge = h.ctx.bridge("mcpManager").expect("the manager has a Remote bridge");
    let before = sessions(&fixture);
    assert_eq!(wait(bridge.call(h.ctx.clone(), "restart".into(), vec![json!("app")])).unwrap(), Value::Null);
    wait_until("app rebuilt", || sessions(&fixture) == before + 1 && state_of(&h, "app").as_deref() == Some("connected"));
    let probed = wait(bridge.call(h.ctx.clone(), "probe".into(), vec![json!("app")])).unwrap();
    assert_eq!((&probed["ok"], &probed["toolNames"]), (&json!(true), &json!(["a", "b"])), "{probed}");
    assert!(wait(bridge.call(h.ctx.clone(), "restart".into(), vec![json!("ghost")])).unwrap_err().contains("unknown server \"ghost\""));
    assert_eq!(wait(bridge.call(h.ctx.clone(), "restart".into(), vec![])).unwrap_err(), "restart: argument 0 must be a string");
    assert_eq!(wait(bridge.call(h.ctx.clone(), "list".into(), vec![])).unwrap_err(), "list() is not available to JavaScript plugins");
}

/// manager.spec.ts "streams the server list on subscription and after each
/// change until the subscriber aborts" and "ends a waiting stream when the
/// manager is disposed".
#[test]
fn watch_streams_lists_until_abort_or_disposal() {
    let fixture = Fixture::new();
    let h = host(&[]);
    let fiber = h.mount("@deepseek-ai/dsh-mcp-manager", json!({}));
    let m = manager(&h);
    let subscriber = AbortSignal::new();
    let mut stream = m.watch(subscriber.clone());
    assert_eq!(wait(stream.next()).unwrap(), Vec::new());
    m.reconfigure(&json!({"srv": entry(&fixture, &legacy_fixture())})).unwrap();
    let deadline = std::time::Instant::now() + Duration::from_secs(20);
    loop {
        let views = wait(stream.next()).unwrap();
        let rendered: Vec<Value> = views.iter().map(|view| json!({"name": view.name, "configured": view.configured, "state": view.status.to_json()["state"]})).collect();
        if rendered == vec![json!({"name": "srv", "configured": true, "state": "connected"})] {
            break;
        }
        assert!(std::time::Instant::now() < deadline, "{rendered:?}");
    }
    subscriber.abort(ErrorValue::plain("done"));
    assert!(wait(stream.next()).is_none());
    let aborted = AbortSignal::new();
    aborted.abort(ErrorValue::plain("early"));
    assert!(wait(m.watch(aborted).next()).is_none());

    let mut waiting = m.watch(AbortSignal::new());
    wait(waiting.next()).unwrap();
    let pending = std::thread::Builder::new().name("watch subscriber".into()).spawn(move || wait(waiting.next())).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let ctx = h.ctx.clone();
    bounded("manager disposal", 30, move || wait(fiber.stop_and_settle(&ctx)));
    assert!(pending.join().unwrap().is_none());
}

/// mcp-account over the real manager: `retry` restarts the server and is
/// reported as the page's own result; without OAuth `connect` and
/// `sign-out` fail as the original does for a server without OAuth.
#[test]
fn an_account_retries_through_the_manager() {
    use super::account::{AccountManager, ServerAccount};
    let fixture = Fixture::new();
    let h = host(&[]);
    h.mount("@deepseek-ai/dsh-mcp-manager", json!({"servers": {"app": entry(&fixture, &legacy_fixture())}}));
    wait_until("app connected", || state_of(&h, "app").as_deref() == Some("connected"));
    let account = ServerAccount::new(&h.ctx, Arc::new(manager(&h)) as Arc<dyn AccountManager>, "app");
    assert_eq!(account.snapshot()["account"]["name"], "app");
    let before = sessions(&fixture);
    let id = wait(account.start("retry")).unwrap();
    assert_eq!(account.snapshot()["result"], json!({"id": id, "kind": "retry", "outcome": "succeeded"}));
    wait_until("app rebuilt", || sessions(&fixture) == before + 1);
    for kind in ["connect", "sign-out"] {
        assert_eq!(wait(account.start(kind)).unwrap_err(), "mcp-manager: OAuth is not configured for this server");
    }
}

/// Grok mcp3 SHOULD-FIX (thread policy): with a host mailbox, the manager
/// worker's host work (instance fibers, status listeners, warnings,
/// disposal) runs on the host thread.
#[test]
fn manager_host_work_runs_on_the_host_thread() {
    let fixture = Fixture::new();
    let h = host(&[]);
    let (mailbox, lane) = crate::mailbox::mailbox("test-host");
    let host_thread = std::thread::Builder::new()
        .name("test-host".into())
        .spawn(move || {
            crate::host_thread::enter();
            let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
            tokio::task::LocalSet::new().block_on(&runtime, lane.run(crate::mailbox::HostCx::new(None)));
        })
        .unwrap();
    h.ctx.provide("hostMailbox", Arc::new(mailbox.clone()), None).unwrap();
    let seen: Arc<Mutex<Vec<(String, bool)>>> = Arc::default();
    let sink = seen.clone();
    h.ctx
        .on::<super::manager::StatusChanged>(Arc::new(move |name: &str, _status: &Value| {
            sink.lock().unwrap().push((name.to_owned(), crate::host_thread::is_host_thread()));
        }))
        .unwrap();
    let fiber = h.mount("@deepseek-ai/dsh-mcp-manager", json!({"servers": {"srv": entry(&fixture, &legacy_fixture())}}));
    wait_until("srv connected", || state_of(&h, "srv").as_deref() == Some("connected"));
    wait_until("a status event", || !seen.lock().unwrap().is_empty());
    let m = manager(&h);
    wait(m.restart("srv")).unwrap();
    wait_until("srv reconnected", || state_of(&h, "srv").as_deref() == Some("connected"));
    let ctx = h.ctx.clone();
    bounded("manager disposal", 30, move || wait(fiber.stop_and_settle(&ctx)));
    let seen = seen.lock().unwrap().clone();
    assert!(seen.iter().all(|(_, on_host)| *on_host), "{seen:?}");
    mailbox.shutdown();
    host_thread.join().unwrap();
}

/// Grok mcp3 BLOCKER: the legacy `tools/call` seam defaults `content: []`
/// only for a body of its own family. Recorded with Node against a raw
/// 2025-11-25 server (trace/legacy-call.mjs).
#[test]
fn legacy_tool_results_default_content_only_for_their_own_family() {
    use super::wire::client::decode_result;
    use super::wire::js_json::stringify;
    let ok = |raw: Value| stringify(&decode_result("tools/call", raw, false).unwrap());
    assert_eq!(ok(json!({"toolResult": "x"})), r#"{"content":[],"toolResult":"x"}"#);
    assert_eq!(ok(json!({"content": [], "toolResult": 1})), r#"{"content":[],"toolResult":1}"#);
    assert_eq!(ok(json!({})), r#"{"content":[]}"#);
    assert_eq!(ok(json!({"requestState": "s", "content": []})), r#"{"content":[],"requestState":"s"}"#);
    assert_eq!(ok(json!({"extra": 1})), r#"{"content":[],"extra":1}"#);
    for key in ["task", "inputRequests", "requestState"] {
        let error = decode_result("tools/call", json!({key: {}}), false).unwrap_err();
        assert_eq!(error.sdk_code(), Some("INVALID_RESULT"));
        assert_eq!(
            error.message,
            format!("Invalid result for tools/call: [\n  {{\n    \"code\": \"custom\",\n    \"message\": \"content is required when the body carries '{key}' \u{2014} another result family cannot default into an empty tools/call success\",\n    \"path\": []\n  }}\n]")
        );
    }
}

/// quickwins (replay cause 7): a directly configured client's `apply`
/// blocks the host thread until the first attempt settled, so the host
/// cannot serve its mailbox meanwhile: the attempt's tool registration runs
/// in that wait, on the host thread.
#[test]
fn a_blocked_apply_registers_its_tools_on_the_host_thread() {
    let fixture = Fixture::new();
    let config = fixture.config("fixture", &modern_fixture(None, false), json!({}));
    bounded("direct client apply", 30, move || {
        crate::host_thread::enter();
        let h = host(&[]);
        // A mailbox nobody serves: work posted there would never run.
        let (mailbox, _idle) = crate::mailbox::mailbox("idle-host");
        h.ctx.provide("hostMailbox", Arc::new(mailbox), None).unwrap();
        h.mount("@deepseek-ai/dsh-mcp-client", config);
        let names = h.names();
        assert!(names.contains(&"mcp__fixture__add".to_owned()), "{names:?}");
    });
}
