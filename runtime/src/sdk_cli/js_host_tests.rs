//! The JavaScript plugin bridge against a real Node child: `agent/created`
//! with `agent.ctx.plugin`, `commands.find` / `commands.register` (the
//! snapshots/sdk/command-identity fixture), `llm/stream` (the
//! snapshots/sdk/manual-compact capture fixture), and the loud refusal of
//! an unbridged listener.
use super::*;
use crate::plugin_host::loader::Catalog;
use crate::plugin_host::registries::llm::{Adapter, Chunks, Llm, ModelInfo};
use crate::plugin_host::{Root, RootFacts};
use crate::plugins::agent_loop::Agents;
use std::collections::VecDeque;
use std::sync::atomic::AtomicUsize;

// The worker check area next to this repository, else the system temp dir.
const CHECKS: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../dsh-rust-port-checks/core-jsbridge"
);

fn temp_dir() -> tempfile::TempDir {
    let base = std::fs::canonicalize(CHECKS)
        .ok()
        .filter(|dir| dir.is_dir())
        .unwrap_or_else(std::env::temp_dir);
    tempfile::Builder::new()
        .prefix("js-host-test-")
        .tempdir_in(base)
        .unwrap()
}

struct Mock;
impl Adapter for Mock {
    fn model_info(&self, _provider: &str, _model: &str) -> Result<ModelInfo, String> {
        Ok(ModelInfo::default())
    }
    fn stream(&self, _options: GenerateOptions) -> BoxStream {
        Box::new(Chunks(VecDeque::from([
            json!({"type": "text-delta", "index": 0, "text": "one"}),
            json!({"type": "finish", "reason": {"kind": "stop"}}),
        ])))
    }
}

struct Harness {
    ctx: Context,
    dir: tempfile::TempDir,
    host: Arc<JsHost>,
}

fn harness() -> Harness {
    let dir = temp_dir();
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
    llm.register_adapter(&ctx, vec!["mock".into()], Arc::new(Mock))
        .unwrap();
    let host = JsHost::start().unwrap();
    Harness { ctx, dir, host }
}

impl Harness {
    /// Write `source` as a module and mount it like a patch row.
    fn mount_js(&self, file: &str, source: &str, config: Value) -> Arc<crate::plugin_host::Fiber> {
        let path = self.dir.path().join(file);
        std::fs::write(&path, source).unwrap();
        let plugin = self.host.import(&path.to_string_lossy()).unwrap();
        self.ctx.plugin(plugin, config, Default::default()).unwrap()
    }
    fn commands(&self) -> Arc<Commands> {
        self.ctx.get::<Commands>("commands").unwrap()
    }
    async fn create(&self, id: &str) -> Result<AgentRef, String> {
        let cwd = self.dir.path().to_string_lossy().into_owned();
        let agents = self.ctx.get::<Agents>("agents").unwrap();
        let agent: AgentRef = agents.create(id, &cwd, "mock", "mock").await?;
        Ok(agent)
    }
}

/// snapshots/sdk/command-identity/runtime.mjs, verbatim.
const COMMAND_IDENTITY: &str = r#"
export const name = 'snapshot-command-identity'
export const inject = ['commands']

export function apply(ctx) {
  ctx.on('agent/created', async ({ agent }) => {
    const permission = ctx.commands.find(agent, 'permission')
    if (permission === undefined) throw new Error('Snapshot requires the native permission definition')
    await agent.ctx.plugin({
      name: 'snapshot-scoped-command-identity',
      inject: ['commands'],
      apply(inner) {
        inner.effect(() => inner.commands.register({ ...permission, name: 'access' }))
        inner.effect(() => inner.commands.register({
          name: 'permission',
          definitionId: 'snapshot/unrelated-permission',
          description: 'Unrelated same-name command',
          handler: () => { throw new Error('SDK must not execute the unrelated command') },
        }))
      },
    })
    if (ctx.commands.find(agent, 'permission')?.definitionId !== 'snapshot/unrelated-permission') {
      throw new Error('Snapshot command shadow did not become active')
    }
  })
}
"#;

fn native_permission(h: &Harness) -> Arc<AtomicUsize> {
    let runs = Arc::new(AtomicUsize::new(0));
    let seen = runs.clone();
    let handler: Arc<CommandHandler> = Arc::new(move |invocation: CommandInvocation| {
        seen.fetch_add(1, Ordering::SeqCst);
        Box::pin(async move {
            Ok(CommandResult::Success {
                text: Some(format!("native{}", invocation.raw_input)),
                source_event_seq: None,
            })
        }) as BoxFuture<'static, Result<CommandResult, String>>
    });
    h.commands()
        .register(
            &h.ctx,
            CommandDefinition {
                definition_id: Some("@deepseek-ai/dsh-permission-presets".into()),
                name: "permission".into(),
                description: "Switch permissions".into(),
                accepts_attachments: false,
                record_input: true,
                handler,
            },
        )
        .unwrap();
    runs
}

#[tokio::test]
async fn agent_created_renames_and_shadows_a_command_for_that_agent() {
    let h = harness();
    let runs = native_permission(&h);
    let fiber = h.mount_js("command-identity.mjs", COMMAND_IDENTITY, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let agent = h.create("s1").await.unwrap();
    let commands = h.commands();
    // The agent sees the shadow under the old name and the native
    // definition under the new one; other agents keep the global one.
    let shadow = commands.find_for("permission", Some("s1")).unwrap();
    assert_eq!(shadow.definition_id.as_deref(), Some("snapshot/unrelated-permission"));
    let access = commands.find_for("access", Some("s1")).unwrap();
    assert_eq!(access.definition_id.as_deref(), Some("@deepseek-ai/dsh-permission-presets"));
    assert_eq!(access.description, "Switch permissions");
    assert!(commands.find_for("access", Some("s2")).is_none());
    let global = commands.find_for("permission", Some("s2")).unwrap();
    assert_eq!(global.definition_id.as_deref(), Some("@deepseek-ai/dsh-permission-presets"));
    let names: Vec<Value> = commands.list_for(&agent).iter().map(|d| d["name"].clone()).collect();
    assert_eq!(names, [json!("access"), json!("permission")]);
    // `/access` runs the native handler.
    let ran = commands
        .execute(&agent, "/access read-only", Vec::new(), crate::plugin_host::registries::never())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        ran.result,
        CommandResult::Success {
            text: Some("native read-only".into()),
            source_event_seq: None
        }
    );
    assert_eq!(runs.load(Ordering::SeqCst), 1);
    // `/permission` reaches the JavaScript handler, which throws.
    let error = commands
        .execute(&agent, "/permission read-only", Vec::new(), crate::plugin_host::registries::never())
        .await
        .unwrap_err();
    assert!(error.contains("SDK must not execute the unrelated command"), "{error}");
    assert_eq!(runs.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn agent_created_listener_failure_fails_the_creation() {
    let h = harness();
    // No native `permission`: the fixture's own guard throws.
    let fiber = h.mount_js("command-identity.mjs", COMMAND_IDENTITY, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let error = h.create("s1").await.err().unwrap();
    assert!(error.contains("Snapshot requires the native permission definition"), "{error}");
}

#[tokio::test]
async fn js_command_handler_results_are_normalized() {
    let h = harness();
    let source = r#"
export const inject = ['commands']
export function apply(ctx) {
  ctx.on('agent/created', async ({ agent }) => {
    await agent.ctx.plugin({
      name: 'scoped',
      inject: ['commands'],
      apply(inner) {
        inner.commands.register({ name: 'echo', description: 'Echo', handler: ({ rawInput, agent: a }) => ({ kind: 'success', text: `${a.id}:${rawInput}` }) })
        inner.commands.register({ name: 'bad', description: 'Bad', handler: () => ({ kind: 'nope' }) })
      },
    })
  })
}
"#;
    let fiber = h.mount_js("echo.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let agent = h.create("s1").await.unwrap();
    let commands = h.commands();
    let ran = commands
        .execute(&agent, "/echo hi", Vec::new(), crate::plugin_host::registries::never())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        ran.result,
        CommandResult::Success {
            text: Some("s1: hi".into()),
            source_event_seq: None
        }
    );
    let error = commands
        .execute(&agent, "/bad", Vec::new(), crate::plugin_host::registries::never())
        .await
        .unwrap_err();
    assert_eq!(error, "command \"bad\" returned unknown result kind \"nope\"");
    assert!(commands.find_for("echo", None).is_none());
}

#[tokio::test]
async fn register_outside_apply_and_unbridged_agent_ctx_fail_loudly() {
    let h = harness();
    let source = r#"
export const inject = ['commands']
export function apply(ctx) {
  ctx.on('agent/created', async ({ agent }) => {
    try {
      ctx.commands.register({ name: 'late', description: 'Late', handler: () => ({ kind: 'success' }) })
    } catch (error) {
      try { agent.ctx.tools } catch (inner) { throw new Error(`${error.message} | ${inner.message}`) }
    }
  })
}
"#;
    let fiber = h.mount_js("late.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let error = h.create("s1").await.err().unwrap();
    assert!(
        error.contains("commands.register() is bridged to JavaScript plugins only while they apply")
            && error.contains("agent.ctx.tools is not bridged to JavaScript plugins yet"),
        "{error}"
    );
}

/// snapshots/sdk/manual-compact/capture-requests.mjs, verbatim.
const CAPTURE: &str = r#"
import { appendFileSync } from 'node:fs'

export function apply(ctx, config) {
  ctx.on('llm/stream', async function* (options, next) {
    appendFileSync(config.path, JSON.stringify({
      provider: options.provider,
      model: options.model,
      purpose: options.purpose,
      maxTokens: options.maxTokens,
      reasoningEffort: options.reasoningEffort,
      messages: options.messages,
      tools: options.tools,
    }) + '\n')
    yield* next()
  })
}
"#;

async fn drain(mut stream: BoxStream) -> Vec<Value> {
    let mut chunks = Vec::new();
    while let Some(chunk) = stream.next().await {
        chunks.push(chunk);
    }
    chunks
}

fn options(session: &str) -> GenerateOptions {
    GenerateOptions {
        provider: "mock".into(),
        model: "m1".into(),
        body: json!({"provider": "mock", "model": "m1", "messages": [{"role": "user", "content": "hi"}], "tools": [], "sessionId": session}),
        session_id: session.into(),
        signal: crate::plugin_host::registries::never(),
    }
}

#[tokio::test]
async fn llm_stream_listener_observes_and_passes_every_chunk() {
    let h = harness();
    let path = h.dir.path().join("requests.jsonl");
    let fiber = h.mount_js(
        "capture.mjs",
        CAPTURE,
        json!({"path": path.to_string_lossy()}),
    );
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let llm = h.ctx.get::<Llm>("llm").unwrap();
    for _ in 0..2 {
        let chunks = drain(llm.stream(&h.ctx, options("s1"))).await;
        assert_eq!(
            chunks,
            [
                json!({"type": "text-delta", "index": 0, "text": "one"}),
                json!({"type": "finish", "reason": {"kind": "stop"}}),
            ]
        );
    }
    let written = std::fs::read_to_string(&path).unwrap();
    let lines: Vec<Value> = written.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines.len(), 2);
    assert_eq!(
        lines[0],
        json!({"provider": "mock", "model": "m1", "messages": [{"role": "user", "content": "hi"}], "tools": []})
    );
    assert!(h.host.streams.lock().unwrap().is_empty());
}

#[tokio::test]
async fn llm_stream_listener_can_rewrite_and_failures_end_the_stream() {
    let h = harness();
    let source = r#"
export function apply(ctx) {
  ctx.on('llm/stream', async function* (options, next) {
    if (options.model === 'boom') throw new Error('listener broke')
    for await (const chunk of next()) {
      yield chunk.type === 'text-delta' ? { ...chunk, text: chunk.text.toUpperCase() } : chunk
    }
  })
}
"#;
    let fiber = h.mount_js("rewrite.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let llm = h.ctx.get::<Llm>("llm").unwrap();
    let chunks = drain(llm.stream(&h.ctx, options("s1"))).await;
    assert_eq!(chunks[0]["text"], "ONE");
    assert_eq!(chunks.len(), 2);
    let mut broken = options("s1");
    broken.model = "boom".into();
    broken.body["model"] = "boom".into();
    let chunks = drain(llm.stream(&h.ctx, broken)).await;
    assert_eq!(
        chunks,
        [crate::plugin_host::registries::llm::thrown_chunk("llm/stream listener failed: listener broke")]
    );
    // A consumer that stops early closes the Node side.
    let mut stream = llm.stream(&h.ctx, options("s1"));
    assert!(stream.next().await.is_some());
    drop(stream);
    assert!(h.host.streams.lock().unwrap().is_empty());
}

#[tokio::test]
async fn an_unbridged_listener_refuses_the_plugin() {
    let h = harness();
    let source = "export function apply(ctx) { ctx.on('session/event', () => {}) }\n";
    let fiber = h.mount_js("observer.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Failed);
    assert_eq!(
        fiber.error().as_deref(),
        Some("listener for \"session/event\" is not bridged to JavaScript plugins yet")
    );
}

#[test]
fn command_results_follow_normalize_result() {
    assert_eq!(
        command_result("c", &json!({"kind": "success"})),
        Ok(CommandResult::Success {
            text: None,
            source_event_seq: None
        })
    );
    assert_eq!(
        command_result("c", &json!({"kind": "success", "text": "t", "sourceEventSeq": 4})),
        Ok(CommandResult::Success {
            text: Some("t".into()),
            source_event_seq: Some(4)
        })
    );
    assert_eq!(
        command_result("c", &json!({"kind": "error", "text": "bad"})),
        Ok(CommandResult::Error { text: "bad".into() })
    );
    assert_eq!(
        command_result("c", &json!({"kind": "error", "text": " "})),
        Err("command \"c\" error text must be a non-empty string".into())
    );
    assert_eq!(
        command_result("c", &json!({"kind": "success", "text": 1})),
        Err("command \"c\" success text must be a string when supplied".into())
    );
    assert_eq!(
        command_result("c", &json!({"kind": "success", "sourceEventSeq": -1})),
        Err("command \"c\" success sourceEventSeq must be a non-negative safe integer when supplied".into())
    );
    assert_eq!(
        command_result("c", &json!(null)),
        Err("command \"c\" handler must return a CommandResult".into())
    );
}

#[tokio::test]
async fn a_command_disposed_while_applying_is_never_registered() {
    let h = harness();
    let source = r#"
export const inject = ['commands']
export function apply(ctx) {
  const dispose = ctx.commands.register({ name: 'gone', description: 'Gone', handler: () => ({ kind: 'success' }) })
  ctx.commands.register({ name: 'kept', description: 'Kept', handler: () => ({ kind: 'success' }) })
  dispose()
}
"#;
    let fiber = h.mount_js("dispose.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let commands = h.commands();
    assert!(commands.find("gone").is_none());
    assert!(commands.find("kept").is_some());
}

#[tokio::test]
async fn dropping_a_stream_during_a_pull_drops_its_waiter() {
    let h = harness();
    let source = r#"
export function apply(ctx) {
  ctx.on('llm/stream', async function* () { await new Promise(() => {}) })
}
"#;
    let fiber = h.mount_js("stuck.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let llm = h.ctx.get::<Llm>("llm").unwrap();
    let mut stream = llm.stream(&h.ctx, options("s1"));
    let pulled = tokio::time::timeout(std::time::Duration::from_millis(300), stream.next()).await;
    assert!(pulled.is_err());
    assert_eq!(h.host.pending.lock().unwrap().len(), 1);
    drop(stream);
    assert!(h.host.pending.lock().unwrap().is_empty());
    assert!(h.host.streams.lock().unwrap().is_empty());
}

#[tokio::test]
async fn found_definitions_are_stable_and_their_native_handler_is_not_callable() {
    let h = harness();
    native_permission(&h);
    let source = r#"
export const inject = ['commands']
export function apply(ctx) {
  ctx.on('agent/created', ({ agent }) => {
    const found = ctx.commands.find(agent, 'permission')
    if (found !== ctx.commands.find(agent, 'permission')) throw new Error('unstable find')
    if (ctx.commands.find(agent, 'missing') !== undefined) throw new Error('found a missing command')
    found.handler({})
  })
}
"#;
    let fiber = h.mount_js("find.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let error = h.create("s1").await.err().unwrap();
    assert!(
        error.contains("calling the native handler of command \"permission\" directly is not bridged to JavaScript plugins yet"),
        "{error}"
    );
}

/// packages/core/tools/tests/fixtures/literal-sdk.ts, verbatim (TypeScript;
/// `@deepseek-ai/dsh-tools` resolves to the bundled helpers here).
const LITERAL_SDK: &str = r#"/** Tool documentation containing literal template syntax for recorded PTC replay. */

import type { Context } from '@deepseek-ai/cordis'
import { defineTool } from '@deepseek-ai/dsh-tools'

export const name = 'literal-sdk'
export const inject = ['tools']

export function apply(ctx: Context): void {
  ctx.tools.register(defineTool({
    name: 'template_echo',
    description: 'Echo template text such as {{item}}, {{model}}, or {{ item }} without substitution.',
    parameters: { text: { type: 'string', required: true } },
    output: {
      schema: { type: 'string' },
      render: (_args, value) => [{ type: 'text', text: value }],
    },
    execute: args => Promise.resolve(args.text),
  }))
}
"#;

/// snapshots/sdk/ptc-cancel/cancel.mjs, verbatim.
const PTC_CANCEL: &str = r#"/** Cancel after the PTC process completes a nested job_list call. */
export const name = 'ptc-cancel-fixture'
export const inject = ['tools']
export function apply(ctx) {
  ctx.on('tools/result', (exec) => {
    if (exec.name === 'job_list' && exec.parent !== undefined && exec.agent !== undefined) {
      exec.agent.cancel({ kind: 'user' })
    }
  })
}
"#;

/// Run one call of `name` through the tools pipeline.
async fn run_tool(h: &Harness, agent: &AgentRef, name: &str, arguments: Value, parent: Option<&str>) -> ToolOutcome {
    let tools = h.ctx.get::<Tools>("tools").unwrap();
    let entry = tools.entry_for(name, Some(&agent.id())).unwrap();
    let call = crate::plugin_host::registries::tools::ToolCall {
        agent: agent.clone(),
        parent: parent.map(str::to_owned),
        root_call_id: parent.map(|_| "root".to_owned()),
        turn: 1,
        step: 1,
        call_id: format!("call-{name}"),
        name: name.to_owned(),
        arguments,
        call_seq: 0,
        signal: crate::plugin_host::registries::never(),
        tool_step: None,
    };
    let prepared = tools.prepare(call, entry, None).await;
    let dispatched = tools.dispatch(prepared).await;
    tools.complete(dispatched).await
}

#[tokio::test]
async fn literal_sdk_registers_template_echo_with_its_output_schema() {
    let h = harness();
    let fiber = h.mount_js("literal-sdk.ts", LITERAL_SDK, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let tools = h.ctx.get::<Tools>("tools").unwrap();
    let entry = tools.entry_for("template_echo", None).unwrap().unwrap();
    // defineTool's projection, recorded by running the original helper.
    assert_eq!(
        entry.definition.to_json(),
        json!({
            "name": "template_echo",
            "description": "Echo template text such as {{item}}, {{model}}, or {{ item }} without substitution.",
            "parameters": {"type": "object", "properties": {"text": {"type": "string"}}, "required": ["text"]},
        })
    );
    assert_eq!(entry.handler.unwrap().output_schema(), Some(json!({"type": "string"})));
    let agent = h.create("s1").await.unwrap();
    let echoed = run_tool(&h, &agent, "template_echo", json!({"text": "a {{item}}"}), None).await;
    assert!(!echoed.is_error, "{:?}", echoed.content);
    assert_eq!(echoed.content, [json!({"type": "text", "text": "a {{item}}"})]);
    assert_eq!(echoed.value, Some(json!("a {{item}}")));
    // defineTool validates its arguments: a HarnessError keeps its identity.
    let invalid = run_tool(&h, &agent, "template_echo", json!({}), None).await;
    assert!(invalid.is_error);
    assert_eq!(
        invalid.content,
        [json!({"type": "text", "text": "Error: invalid arguments: missing required property \"text\""})]
    );
    let info = invalid.error.unwrap().info.unwrap();
    assert_eq!((info.name.as_str(), info.code.as_str()), ("ToolArgsError", "INVALID_ARGS"));
    // Unloading the plugin withdraws the tool.
    fiber.stop_and_settle(&h.ctx).await;
    assert!(tools.entry_for("template_echo", None).unwrap().is_none());
}

#[tokio::test]
async fn a_javascript_tool_value_is_validated_and_rendered_as_the_original_pipeline_does() {
    let h = harness();
    let source = r#"
export const inject = ['tools']
const tool = (name, execute, render = (_args, value) => [{ type: 'text', text: String(value) }]) => ({
  name, description: name, parameters: { type: 'object', properties: {} },
  output: { schema: { type: 'string' }, render }, execute,
})
export function apply(ctx) {
  ctx.tools.register(tool('wrong_type', async () => 5))
  ctx.tools.register(tool('bad_render', async () => 'x', () => { throw new Error('boom') }))
  ctx.tools.register(tool('plain_throw', async () => { throw new Error('plain') }))
  ctx.tools.register(tool('one_block', async () => 'x', () => ({ type: 'text', text: 'x' })))
}
"#;
    let fiber = h.mount_js("values.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let agent = h.create("s1").await.unwrap();
    let wrong = run_tool(&h, &agent, "wrong_type", json!({}), None).await;
    assert_eq!(
        wrong.content,
        [json!({"type": "text", "text": "Error: tool \"wrong_type\" returned invalid output: \"value\" must be a string"})]
    );
    assert_eq!(wrong.error.unwrap().info.unwrap().code, "INVALID_TOOL_OUTPUT");
    let render = run_tool(&h, &agent, "bad_render", json!({}), None).await;
    assert_eq!(
        render.content,
        [json!({"type": "text", "text": "Error: tool \"bad_render\" returned invalid output: output.render failed: boom"})]
    );
    let shape = run_tool(&h, &agent, "one_block", json!({}), None).await;
    assert_eq!(
        shape.content,
        [json!({"type": "text", "text": "Error: tool \"one_block\" returned invalid output: output.render must return an array of content blocks"})]
    );
    let plain = run_tool(&h, &agent, "plain_throw", json!({}), None).await;
    assert_eq!(plain.content, [json!({"type": "text", "text": "Error: plain"})]);
    assert!(plain.error.unwrap().info.is_none());
}

#[tokio::test]
async fn unbridged_tool_members_refuse_the_registration() {
    let h = harness();
    let source = r#"
export const inject = ['tools']
export function apply(ctx) {
  ctx.tools.register({
    name: 'slow', description: '', parameters: {}, timeoutMs: 5,
    output: { schema: {}, render: () => [] }, execute: async () => null,
  })
}
"#;
    let fiber = h.mount_js("unbridged-tool.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Failed);
    assert_eq!(
        fiber.error().as_deref(),
        Some("tool \"slow\": timeoutMs is not bridged to JavaScript plugins yet")
    );
}

/// An agent that records `agent.cancel` (the pipeline runs on its context).
struct CancelProbe {
    ctx: Context,
    cancels: Mutex<Vec<(crate::agent_inbox_driver::CancelCause, bool)>>,
}

impl crate::plugin_host::registries::AgentHandle for CancelProbe {
    fn id(&self) -> String {
        "probe".into()
    }
    fn header(&self) -> Value {
        json!({})
    }
    fn cwd(&self) -> String {
        String::new()
    }
    fn context(&self) -> Context {
        self.ctx.clone()
    }
    fn append(&self, _: &str, _: Value, _: Option<Vec<u64>>, _: bool) -> Result<u64, String> {
        Ok(0)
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
    fn status(&self) -> crate::plugin_host::registries::AgentStatusKind {
        crate::plugin_host::registries::AgentStatusKind::Running
    }
    fn cancel(&self, cause: crate::agent_inbox_driver::CancelCause, keep_inbox: bool) -> Result<(), String> {
        self.cancels.lock().unwrap().push((cause, keep_inbox));
        Ok(())
    }
}

fn native_job_list(h: &Harness) {
    struct JobList;
    impl ToolHandler for JobList {
        fn execute(&self, _call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
            Box::pin(async { ToolOutcome::success(vec![json!({"type": "text", "text": "[]"})], json!([])) })
        }
    }
    let tools = h.ctx.get::<Tools>("tools").unwrap();
    let definition = ToolDefinition {
        name: "job_list".into(),
        description: String::new(),
        parameters: json!({"type": "object", "properties": {}}),
        defer_loading: false,
    };
    tools.register(&h.ctx, definition, Some(Arc::new(JobList))).unwrap();
}

#[tokio::test]
async fn ptc_cancel_cancels_the_agent_when_a_nested_job_list_settles() {
    let h = harness();
    native_job_list(&h);
    let fiber = h.mount_js("cancel.mjs", PTC_CANCEL, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let probe = Arc::new(CancelProbe {
        ctx: h.ctx.clone(),
        cancels: Mutex::default(),
    });
    let agent: AgentRef = probe.clone();
    // A model-direct call has no parent: no cancellation.
    let direct = run_tool(&h, &agent, "job_list", json!({}), None).await;
    assert!(!direct.is_error);
    assert!(probe.cancels.lock().unwrap().is_empty());
    // A program call: cancelled with the user cause, before the pipeline
    // returns its result (the original's emit runs the listener in place).
    let nested = run_tool(&h, &agent, "job_list", json!({}), Some("outer")).await;
    assert!(!nested.is_error);
    assert_eq!(
        *probe.cancels.lock().unwrap(),
        [(crate::agent_inbox_driver::CancelCause::User, false)]
    );
}

#[tokio::test]
async fn tools_result_listeners_see_the_execution_and_their_failures_are_contained() {
    let h = harness();
    native_job_list(&h);
    let source = r#"
export const inject = ['tools']
export function apply(ctx) {
  ctx.on('tools/result', (exec, result) => {
    if (typeof exec.parent !== 'symbol' || typeof exec.token !== 'symbol') throw new Error('tokens')
    if (exec.callId !== 'call-job_list' || exec.rootCallId !== 'root' || result.isError) throw new Error('exec')
    if (Object.isFrozen(result) !== true || result.value.length !== 0) throw new Error('result')
    exec.agent.cancel({ kind: 'hook', reason: 'seen' }, { keepInbox: true })
    exec.agent.cancel({ kind: 'nope' })
  })
  ctx.on('tools/result', () => { throw new Error('second listener fails') })
  ctx.on('tools/result', (exec) => { exec.deferContext })
}
"#;
    let fiber = h.mount_js("observer.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let probe = Arc::new(CancelProbe {
        ctx: h.ctx.clone(),
        cancels: Mutex::default(),
    });
    let agent: AgentRef = probe.clone();
    let nested = run_tool(&h, &agent, "job_list", json!({}), Some("outer")).await;
    // Listener failures do not change the result; valid cancels apply.
    assert!(!nested.is_error);
    assert_eq!(
        *probe.cancels.lock().unwrap(),
        [(
            crate::agent_inbox_driver::CancelCause::Hook {
                reason: "seen".into()
            },
            true
        )]
    );
}

/// snapshots/sdk/desktop-context/clock.mjs, verbatim.
const SNAPSHOT_CLOCK: &str = r#"/** Pin model-visible time for this isolated recorded-session process. */
export function apply(ctx) {
  const original = Date.now
  ctx.effect(() => {
    Date.now = () => 1792108800000
    return () => { Date.now = original }
  }, 'snapshot clock')
}
"#;

/// The clock cases change the process-wide clock: one at a time.
static CLOCK_TESTS: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

fn clock_entries(host: &Arc<JsHost>) -> usize {
    DATE_NOW
        .lock()
        .unwrap()
        .iter()
        .filter(|entry| std::ptr::eq(entry.as_ptr(), Arc::as_ptr(host)))
        .count()
}

#[tokio::test]
async fn a_plugin_that_replaces_date_now_sets_the_process_clock_until_it_unloads() {
    let _serial = CLOCK_TESTS.lock().await;
    let h = harness();
    let fiber = h.mount_js("clock.mjs", SNAPSHOT_CLOCK, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let pinned = (date_now(), crate::plugins::now_ms());
    // Session events are stamped with the same clock (`time`).
    let agent = h.create("s1").await.unwrap();
    agent.append("session/title", json!({"title": "t", "messageSeqs": [], "source": {"kind": "user"}}), None, false).unwrap();
    let times: Vec<Value> = agent.snapshot_events(0, None).iter().map(|event| event["time"].clone()).collect();
    assert!(!times.is_empty());
    assert!(times.iter().all(|time| *time == json!(1792108800000u64)), "{times:?}");
    fiber.stop_and_settle(&h.ctx).await;
    let restored = date_now();
    assert_eq!(pinned, (Some(1792108800000.0), 1792108800000));
    assert_eq!(restored, None);
    assert_ne!(crate::plugins::now_ms(), 1792108800000);
}

#[tokio::test]
async fn a_failing_date_now_replacement_reads_the_system_clock_and_hosts_keep_their_own_entries() {
    let _serial = CLOCK_TESTS.lock().await;
    let pinned = harness();
    let fiber = pinned.mount_js("clock.mjs", SNAPSHOT_CLOCK, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let broken = harness();
    let source = "export function apply(ctx) {\n  const original = Date.now\n  ctx.effect(() => { Date.now = () => { throw new Error('no clock') }; return () => { Date.now = original } })\n}\n";
    let other = broken.mount_js("broken-clock.mjs", source, json!({}));
    assert_eq!(other.state(), FiberState::Active, "{:?}", other.error());
    assert_eq!((clock_entries(&pinned.host), clock_entries(&broken.host)), (1, 1));
    assert_eq!(pinned.host.date_now(), Some(1792108800000.0));
    assert_eq!(broken.host.date_now(), None, "a throwing replacement falls back to the system clock");
    // Restoring one host's clock leaves the other's entry.
    other.stop_and_settle(&broken.ctx).await;
    assert_eq!((clock_entries(&pinned.host), clock_entries(&broken.host)), (1, 0));
    assert_eq!(date_now(), Some(1792108800000.0));
    fiber.stop_and_settle(&pinned.ctx).await;
    assert_eq!(clock_entries(&pinned.host), 0);
}

#[tokio::test]
async fn agent_cancel_outside_a_tools_result_listener_fails_loudly() {
    let h = harness();
    let source = "export function apply(ctx) { ctx.on('agent/created', ({ agent }) => agent.cancel({ kind: 'user' })) }\n";
    let fiber = h.mount_js("cancel-hook.mjs", source, json!({}));
    assert_eq!(fiber.state(), FiberState::Active, "{:?}", fiber.error());
    let error = h.create("s1").await.err().unwrap();
    assert!(
        error.contains("agent.cancel() is bridged to JavaScript plugins only inside a synchronous tools/result listener"),
        "{error}"
    );
}
