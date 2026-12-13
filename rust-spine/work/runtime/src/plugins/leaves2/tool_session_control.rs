//! `@deepseek-ai/dsh-tool-session-control`
//! (packages/session/tool-session-control/src/index.ts): the
//! `session_send_message` tool, which steers a model-authored message into
//! another ordinary Session under the caller's real identity.
//!
//! [`SessionController`] is the `sessionController` contract
//! (api/session-controller agent.ts `resolveAgent`): the desktop provides
//! it on its plugin root (the Web Session controller is served by
//! the shell); without a provider the plugin's inject keeps it pending, as
//! in a composition without the Web Session controller. `workspaceRegistry`
//! is the interim [`WorkspaceRegistryService`] the subagent port already
//! reads. The tool's `presentCall` (the Host card: generic, `Send message`,
//! raw input = session id, content = message) is its handler's
//! [`ToolHandler::present_call`].
//!
//! Known difference: a cancellation fails with `This operation was aborted`
//! (port signals carry no reason).
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::tools::{
    ToolDefinition, ToolErrorInfo, ToolHandler, ToolInvocation, ToolOutcome, Tools, TOOL_ABORTED,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::subagent::archive_admission::WorkspaceRegistryService;
use serde_json::{json, Value};
use std::sync::Arc;

pub const PACKAGE: &str = "@deepseek-ai/dsh-tool-session-control";
/// Cordis plugin name.
pub const NAME: &str = "tool-session-control";
pub const TOOL: &str = "session_send_message";

// The `sessionController` contract (agent.ts `resolveAgent`), provided by
// the desktop root (`desktop_sessions::SpineSessionAgents`).

/// The service name.
pub const CONTROLLER_SERVICE: &str = "sessionController";
/// `session/not-found`: no stored ordinary Session has the identity.
pub const NOT_FOUND: &str = "session/not-found";
/// `session/agent-busy`: subagent routing owns the identity.
pub const AGENT_BUSY: &str = "session/agent-busy";
/// `session/writer-held`: another writer owns the Session's log.
pub const WRITER_HELD: &str = "session/writer-held";
/// `gateway/internal`: any other resume failure.
pub const INTERNAL: &str = "gateway/internal";

/// A `RemoteError` from the Session controller.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControllerError {
    pub code: String,
    pub message: String,
}

impl ControllerError {
    pub fn new(code: &str, message: impl Into<String>) -> Self {
        Self { code: code.to_owned(), message: message.into() }
    }

    /// `apiSessionSubagentOwnershipError(sessionId)`.
    pub fn subagent_owned(id: &str) -> Self {
        Self::new(AGENT_BUSY, format!("session \"{id}\" is owned by subagent routing"))
    }

    /// `ApiSessionNotFound` as its `RemoteError`.
    pub fn not_found(id: &str) -> Self {
        Self::new(NOT_FOUND, format!("session \"{id}\" not found"))
    }
}

/// `ctx.sessionController.resolveAgent(id)`. The controller owns the
/// restoration and shares it among its callers: the returned future only
/// waits for it, so dropping that future (a caller stops waiting at
/// cancellation) must not cancel the restoration itself.
pub trait SessionController: Send + Sync {
    fn resolve_agent(&self, id: &str) -> BoxFuture<'static, Result<AgentRef, ControllerError>>;
}

/// The stored form of the `sessionController` service.
pub struct SessionControllerService(pub Arc<dyn SessionController>);

pub fn definition() -> ToolDefinition {
    ToolDefinition {
        name: TOOL.into(),
        description: "Send a message to an independent session. Use this tool only when the user explicitly asks you to send a message to another session.".into(),
        parameters: json!({
            "type": "object",
            "properties": {
                "session_id": {"type": "string", "description": "The target session ID."},
                "message": {"type": "string", "description": "Nonblank message to deliver."},
            },
            "required": ["session_id", "message"],
        }),
        defer_loading: false,
    }
}

/// `presentCall(args)`: the Host card of a call.
pub fn present_call(args: &Value) -> Value {
    json!({
        "card": "generic",
        "kind": "other",
        "title": "Send message",
        "rawInput": args["session_id"],
        "content": [{"type": "text", "text": args["message"]}],
    })
}

fn failure(message: impl Into<String>, name: &str, code: &str) -> ToolOutcome {
    ToolOutcome::failure(message, Some(ToolErrorInfo { name: name.into(), code: code.into(), reason: None }))
}

fn aborted() -> ToolOutcome {
    failure("This operation was aborted", "AbortError", TOOL_ABORTED)
}

struct SendMessage {
    ctx: Context,
}

impl SendMessage {
    fn archived(&self, id: &str) -> Result<(), ToolOutcome> {
        let archived = self
            .ctx
            .get::<WorkspaceRegistryService>("workspaceRegistry")
            .map(|registry| (registry.0)())
            .unwrap_or_default();
        if archived.iter().any(|known| known == id) {
            return Err(failure(
                format!("session \"{id}\" is archived; unarchive it before sending a message"),
                "SessionMessageError",
                "SESSION_MESSAGE_ARCHIVED",
            ));
        }
        Ok(())
    }

    async fn run(&self, call: ToolInvocation) -> Result<ToolOutcome, ToolOutcome> {
        let violations = crate::plugins::fs::schema::validate(&definition().parameters, &call.arguments, "");
        if !violations.is_empty() {
            return Err(failure(format!("invalid arguments: {}", violations.join("; ")), "ToolArgsError", "INVALID_ARGS"));
        }
        let caller = call.agent.id();
        let text = call.arguments["message"].as_str().unwrap_or_default().to_owned();
        if crate::plugins::fs::schema::js_trim(&text).is_empty() {
            return Err(failure(
                "invalid arguments: message must contain non-whitespace text",
                "ToolArgsError",
                "INVALID_ARGS",
            ));
        }
        let id = call.arguments["session_id"].as_str().unwrap_or_default().to_owned();
        if id == caller {
            return Err(failure(
                "session_send_message requires another session",
                "SessionMessageError",
                "SESSION_MESSAGE_SELF",
            ));
        }
        self.archived(&id)?;
        let controller = self
            .ctx
            .get::<SessionControllerService>(CONTROLLER_SERVICE)
            .ok_or_else(|| ToolOutcome::failure("the sessionController service is unavailable", None))?;
        // Stop waiting at cancellation; the shared restoration keeps its owner.
        if *call.signal.borrow() {
            return Err(aborted());
        }
        let mut signal = call.signal.clone();
        let found = tokio::select! {
            biased;
            _ = signal.wait_for(|fired| *fired) => return Err(aborted()),
            found = controller.0.resolve_agent(&id) => found,
        };
        let agent = match found {
            Ok(agent) => agent,
            Err(error) if error.code == "session/agent-busy" => {
                return Err(failure(
                    format!("session \"{id}\" is not available to session_send_message"),
                    "SessionMessageError",
                    "SESSION_MESSAGE_SUBAGENT_OWNED",
                ))
            }
            Err(error) => return Err(failure(error.message, "RemoteError", &error.code)),
        };
        if *call.signal.borrow() {
            return Err(aborted());
        }
        self.archived(&id)?;
        let message = crate::plugins::agentflow::user_message(
            vec![
                json!({"type": "text", "text": format!("Session {caller} sent a message: ")}),
                json!({"type": "text", "text": text}),
            ],
            json!({"kind": "agent-message", "form": "relay", "senderSessionId": caller}),
        );
        let message_id = message["id"].clone();
        agent.steer(message).map_err(|error| ToolOutcome::failure(error, None))?;
        let value = json!({"message_id": message_id});
        Ok(ToolOutcome::success(vec![json!({"type": "text", "text": value.to_string()})], value))
    }
}

impl ToolHandler for SendMessage {
    fn present_call(&self, args: &Value) -> Option<Value> {
        Some(present_call(args))
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let this = SendMessage { ctx: self.ctx.clone() };
        Box::pin(async move {
            match this.run(call).await {
                Ok(outcome) | Err(outcome) => outcome,
            }
        })
    }
}

struct ToolSessionControl;

impl Plugin for ToolSessionControl {
    fn name(&self) -> &str {
        NAME
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "sessionController", "workspaceRegistry"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
        tools.register(ctx, definition(), Some(Arc::new(SendMessage { ctx: ctx.clone() })))?;
        Ok(())
    }
}

pub fn plugin() -> Arc<dyn Plugin> {
    Arc::new(ToolSessionControl)
}

#[cfg(test)]
mod tests {
    //! packages/session/tool-session-control/tests/tool-session-control.spec.ts
    use super::*;
    use crate::plugin_host::registries::{AgentHandle, AgentStatusKind};
    use crate::plugins::context::testkit::{self, Clock, TestAgent};
    use std::collections::HashMap;
    use std::sync::Mutex;
    use tokio::sync::watch;

    /// A Session whose `steer` queues (or fails), over a [`TestAgent`] log.
    struct Steered {
        inner: Arc<TestAgent>,
        steered: Mutex<Vec<Value>>,
        fail: Option<String>,
    }

    impl AgentHandle for Steered {
        fn id(&self) -> String {
            self.inner.id()
        }
        fn header(&self) -> Value {
            self.inner.header()
        }
        fn cwd(&self) -> String {
            self.inner.cwd()
        }
        fn context(&self) -> Context {
            self.inner.context()
        }
        fn append(&self, kind: &str, data: Value, seqs: Option<Vec<u64>>, surface: bool) -> Result<u64, String> {
            self.inner.append(kind, data, seqs, surface)
        }
        fn messages(&self) -> Result<Vec<Value>, String> {
            self.inner.messages()
        }
        fn inject(&self, message: Value) -> Result<(), String> {
            self.inner.inject(message)
        }
        fn event_at(&self, seq: u64) -> Option<Arc<Value>> {
            self.inner.event_at(seq)
        }
        fn snapshot_events(&self, from: u64, to: Option<u64>) -> Vec<Arc<Value>> {
            self.inner.snapshot_events(from, to)
        }
        fn status(&self) -> AgentStatusKind {
            AgentStatusKind::Idle
        }
        fn steer(&self, message: Value) -> Result<(), String> {
            if let Some(error) = &self.fail {
                return Err(error.clone());
            }
            self.steered.lock().unwrap().push(message);
            Ok(())
        }
    }

    type Answer = Arc<dyn Fn(&str) -> BoxFuture<'static, Result<AgentRef, ControllerError>> + Send + Sync>;

    struct Controller {
        calls: Mutex<Vec<String>>,
        answer: Mutex<Answer>,
    }

    impl SessionController for Controller {
        fn resolve_agent(&self, id: &str) -> BoxFuture<'static, Result<AgentRef, ControllerError>> {
            self.calls.lock().unwrap().push(id.to_owned());
            let answer = self.answer.lock().unwrap().clone();
            answer(id)
        }
    }

    struct Harness {
        ctx: Context,
        fiber: Arc<crate::plugin_host::Fiber>,
        caller: Arc<Steered>,
        target: Arc<Steered>,
        archived: Arc<Mutex<Vec<String>>>,
        controller: Arc<Controller>,
        _dir: tempfile::TempDir,
    }

    fn steered(id: &str, fail: Option<&str>) -> Arc<Steered> {
        Arc::new(Steered { inner: TestAgent::new(id, &Clock::at(0.0)), steered: Mutex::default(), fail: fail.map(str::to_owned) })
    }

    fn setup_with(target_fail: Option<&str>) -> Harness {
        let dir = testkit::scratch("session-control");
        let ctx = testkit::root_at(dir.path(), HashMap::new());
        ctx.provide("tools", Tools::new(), None).unwrap();
        let caller = steered("sender", None);
        let target = steered("recipient", target_fail);
        let live: HashMap<String, AgentRef> =
            [("sender".to_owned(), caller.clone() as AgentRef), ("recipient".to_owned(), target.clone() as AgentRef)].into();
        let live = Arc::new(live);
        let default: Answer = Arc::new(move |id: &str| {
            let found = live.get(id).cloned().ok_or_else(|| ControllerError {
                code: "session/not-found".into(),
                message: format!("session \"{id}\" not found"),
            });
            Box::pin(async move { found })
        });
        let controller = Arc::new(Controller { calls: Mutex::default(), answer: Mutex::new(default) });
        ctx.provide("sessionController", Arc::new(SessionControllerService(controller.clone())), None).unwrap();
        let archived: Arc<Mutex<Vec<String>>> = Arc::default();
        let read = archived.clone();
        ctx.provide(
            "workspaceRegistry",
            Arc::new(WorkspaceRegistryService(Arc::new(move || read.lock().unwrap().clone()))),
            None,
        )
        .unwrap();
        let fiber = testkit::mount(&ctx, plugin(), Value::Null);
        Harness { ctx, fiber, caller, target, archived, controller, _dir: dir }
    }

    fn setup() -> Harness {
        setup_with(None)
    }

    async fn call_with(h: &Harness, args: Value, signal: watch::Receiver<bool>) -> ToolOutcome {
        SendMessage { ctx: h.ctx.clone() }
            .execute(ToolInvocation {
                agent: h.caller.clone(),
                turn: 1,
                step: 1,
                call_id: "send-call".into(),
                name: TOOL.into(),
                arguments: args,
                call_seq: 0,
                signal,
            })
            .await
    }

    async fn call(h: &Harness, args: Value) -> ToolOutcome {
        let (_tx, signal) = watch::channel(false);
        call_with(h, args, signal).await
    }

    fn info(outcome: &ToolOutcome) -> (String, String) {
        let info = outcome.error.as_ref().unwrap().info.clone().unwrap();
        (info.name, info.code)
    }

    #[tokio::test]
    async fn delivers_under_the_real_sender() {
        let h = setup();
        let result = call(&h, json!({"session_id": "recipient", "message": "  Please review.\nKeep the context.  ", "sender": "forged"})).await;
        assert_eq!(*h.controller.calls.lock().unwrap(), ["recipient"]);
        let steered = h.target.steered.lock().unwrap().clone();
        assert_eq!(steered.len(), 1);
        let message = &steered[0];
        assert_eq!(message["source"], json!({"kind": "agent-message", "form": "relay", "senderSessionId": "sender"}));
        assert_eq!(
            message["content"],
            json!([{"type": "text", "text": "Session sender sent a message: "}, {"type": "text", "text": "  Please review.\nKeep the context.  "}])
        );
        assert_eq!(message["role"], "user");
        assert!(!result.is_error);
        assert_eq!(result.content, [json!({"type": "text", "text": json!({"message_id": message["id"]}).to_string()})]);
        assert!(h.caller.steered.lock().unwrap().is_empty());
    }

    /// The `sender` key is not declared but the original's schema allows
    /// extra keys on the top-level object, so the call succeeds above.
    #[tokio::test]
    async fn rejects_a_blank_message_before_activation() {
        let h = setup();
        for message in ["", " ", "\t\n"] {
            let result = call(&h, json!({"session_id": "recipient", "message": message})).await;
            assert!(result.is_error);
            assert_eq!(info(&result), ("ToolArgsError".into(), "INVALID_ARGS".into()));
        }
        assert!(h.controller.calls.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn refuses_to_message_itself() {
        let h = setup();
        let result = call(&h, json!({"session_id": "sender", "message": "Hello"})).await;
        assert_eq!(info(&result), ("SessionMessageError".into(), "SESSION_MESSAGE_SELF".into()));
        assert!(h.controller.calls.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn rejects_archived_targets_before_activation_and_after_an_activation_wait() {
        let h = setup();
        h.archived.lock().unwrap().push("recipient".into());
        let result = call(&h, json!({"session_id": "recipient", "message": "Hello"})).await;
        assert_eq!(info(&result), ("SessionMessageError".into(), "SESSION_MESSAGE_ARCHIVED".into()));
        assert!(h.controller.calls.lock().unwrap().is_empty());
        h.archived.lock().unwrap().clear();
        let archived = h.archived.clone();
        let target = h.target.clone() as AgentRef;
        *h.controller.answer.lock().unwrap() = Arc::new(move |_id: &str| {
            archived.lock().unwrap().push("recipient".into());
            let target = target.clone();
            Box::pin(async move { Ok(target) })
        });
        let result = call(&h, json!({"session_id": "recipient", "message": "Hello"})).await;
        assert_eq!(info(&result), ("SessionMessageError".into(), "SESSION_MESSAGE_ARCHIVED".into()));
        assert!(h.target.steered.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn reports_subagent_targets_as_unavailable_and_keeps_other_controller_failures() {
        let h = setup();
        let previous = h.controller.answer.lock().unwrap().clone();
        *h.controller.answer.lock().unwrap() = Arc::new(|_id: &str| {
            Box::pin(async {
                Err(ControllerError { code: "session/agent-busy".into(), message: "session \"child\" is owned by subagent routing".into() })
            })
        });
        let subagent = call(&h, json!({"session_id": "child", "message": "Hello"})).await;
        assert_eq!(info(&subagent), ("SessionMessageError".into(), "SESSION_MESSAGE_SUBAGENT_OWNED".into()));
        assert_eq!(subagent.content, [json!({"type": "text", "text": "Error: session \"child\" is not available to session_send_message"})]);
        *h.controller.answer.lock().unwrap() = previous;
        let missing = call(&h, json!({"session_id": "missing", "message": "Hello"})).await;
        assert!(missing.is_error);
        assert_eq!(info(&missing).1, "session/not-found");
    }

    #[tokio::test]
    async fn stops_waiting_at_cancellation_and_never_delivers_after_the_activation_settles() {
        let h = setup();
        let (release, gate) = watch::channel(false);
        let target = h.target.clone() as AgentRef;
        *h.controller.answer.lock().unwrap() = Arc::new(move |_id: &str| {
            let mut gate = gate.clone();
            let target = target.clone();
            Box::pin(async move {
                let _ = gate.wait_for(|open| *open).await;
                Ok(target)
            })
        });
        let (cancel, signal) = watch::channel(false);
        let mut pending = Box::pin(call_with(&h, json!({"session_id": "recipient", "message": "Hello"}), signal));
        let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
        assert!(std::future::Future::poll(pending.as_mut(), &mut cx).is_pending());
        assert_eq!(h.controller.calls.lock().unwrap().len(), 1);
        cancel.send_replace(true);
        let result = pending.await;
        assert_eq!(info(&result), ("AbortError".into(), "ABORTED".into()));
        release.send_replace(true);
        tokio::task::yield_now().await;
        assert!(h.target.steered.lock().unwrap().is_empty());
    }

    #[tokio::test]
    async fn reports_an_inbox_write_failure() {
        let h = setup_with(Some("inbox write failed"));
        let result = call(&h, json!({"session_id": "recipient", "message": "Hello"})).await;
        assert!(result.is_error);
        assert_eq!(result.error.unwrap().message, "inbox write failed");
    }

    #[test]
    fn keeps_the_host_presentation_and_the_schema_order() {
        // `ctx.tools.get('session_send_message')?.presentCall?.(args)`.
        let h = setup();
        let tools = h.ctx.get::<Tools>("tools").unwrap();
        assert_eq!(
            tools.present_call(TOOL, None, &json!({"session_id": "recipient", "message": "Review this"})),
            Some(json!({"card": "generic", "kind": "other", "title": "Send message", "rawInput": "recipient", "content": [{"type": "text", "text": "Review this"}]}))
        );
        let parameters = definition().parameters;
        let keys: Vec<&String> = parameters["properties"].as_object().unwrap().keys().collect();
        assert_eq!(keys, ["session_id", "message"]);
        assert_eq!(parameters["required"], json!(["session_id", "message"]));
    }

    #[test]
    fn removes_the_tool_on_unload() {
        let h = setup();
        let tools = h.ctx.get::<Tools>("tools").unwrap();
        assert!(tools.definitions().iter().any(|d| d.name == TOOL));
        h.fiber.stop(&h.ctx);
        assert!(!tools.definitions().iter().any(|d| d.name == TOOL));
    }
}
