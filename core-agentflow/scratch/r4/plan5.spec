<<<<
//! `exit_plan_mode` is not registered: it needs per-agent tool admission and
//! `userQuestions`, which the Rust host does not expose yet.
use super::interim_host::{
    session_of, AgentControl, ProjectionDefinition, ProjectionHandle, SessionProjections,
    SurfaceOp, TurnBoundary,
};
use super::{js_trim, text_block, user_message, HarnessError};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepDecision, PreStepNext};
====
//! `exit_plan_mode` presents the plan for review through `userQuestions`
//! and, on approval, leaves plan mode at the next accepted step. The Rust
//! tools registry has no per-agent admission (spine ask 24), so the tool is
//! offered to every agent and refuses outside plan mode.
use super::interim_host::{
    session_of, user_questions, AgentControl, ProjectionDefinition, ProjectionHandle,
    SessionProjections, SurfaceOp, TurnBoundary,
};
use super::repeat_tool_reminder::instance_of;
use super::{args_error, js_trim, text_block, tool_error, tool_text, user_message, validate_args, FnTool, HarnessError};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{
    AgentDisposed, AgentPreStep, PreStep, PreStepDecision, PreStepNext,
};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolInvocation, ToolOutcome, Tools};
>>>>
<<<<
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// The model-facing exit tool's name.
pub const EXIT_PLAN_MODE: &str = "exit_plan_mode";
====
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock, Mutex};

/// The model-facing exit tool's name.
pub const EXIT_PLAN_MODE: &str = "exit_plan_mode";

/// The review question's id, echoed in the answer.
const REVIEW_ID: &str = "plan-review";
const APPROVE_LABEL: &str = "Approve";
const KEEP_PLANNING_LABEL: &str = "Keep planning";

const EXIT_DESCRIPTION: &str = "Use only in plan mode. Present your plan for the user's review and, on approval, leave plan mode. The user may approve (carry out the plan from your next step) or keep planning — their feedback comes back in the tool result; revise and present again.";

static EXIT_PARAMETERS: LazyLock<Value> = LazyLock::new(|| {
    json!({"type": "object", "properties": {
        "plan": {"type": "string", "description": "The complete plan, as markdown, starting with a # heading that names it."}
    }, "required": ["plan"]})
});

static PLAN_HEADING: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(r"^#\s+\S").expect("heading pattern"));
>>>>
<<<<
    pending: Mutex<HashMap<String, Intent>>,
}
====
    /// Pending selections per agent instance (the original's
    /// `WeakMap<Session, …>`): a replacement agent with the same id never
    /// inherits one.
    pending: Mutex<HashMap<(String, usize), Intent>>,
    /// Set when the plugin unloads (a review may outlive it).
    disposed: AtomicBool,
}

fn key(agent: &AgentRef) -> (String, usize) {
    (agent.id(), instance_of(agent))
}
>>>>
<<<<
        self.pending.lock().unwrap().get(&agent.id()).copied()
====
        self.pending.lock().unwrap().get(&key(agent)).copied()
>>>>
<<<<
            self.pending.lock().unwrap().insert(
                agent.id(),
====
            self.pending.lock().unwrap().insert(
                key(agent),
>>>>
<<<<
        if active == logged {
            self.pending.lock().unwrap().remove(&agent.id());
            return Ok(SetOutcome::Cancelled);
        }
====
        if active == logged {
            self.pending.lock().unwrap().remove(&key(agent));
            return Ok(SetOutcome::Cancelled);
        }
>>>>
<<<<
            .map_err(|error| HarnessError::new("Error", error, ""))?;
        self.pending.lock().unwrap().remove(&agent.id());
        AgentControl::inject(agent, &narration(active))
====
            .map_err(|error| HarnessError::new("Error", error, ""))?;
        self.pending.lock().unwrap().remove(&key(agent));
        AgentControl::inject(agent, &narration(active))
>>>>
<<<<
        if pending.active == logged {
            self.pending.lock().unwrap().remove(&agent.id());
            return Ok(None);
        }
====
        if pending.active == logged {
            self.pending.lock().unwrap().remove(&key(agent));
            return Ok(None);
        }
>>>>
<<<<
        self.pending.lock().unwrap().remove(&agent.id());
        Ok(pending.narrate.then(|| narration(pending.active)))
    }
}
====
        self.pending.lock().unwrap().remove(&key(agent));
        Ok(pending.narrate.then(|| narration(pending.active)))
    }

    /// The `exit_plan_mode` body (index.ts:312-416): review the plan through
    /// `userQuestions`; on approval leave plan mode silently at the next
    /// accepted step. `Ok` is the rendered result, `Err` the thrown message.
    async fn exit(&self, ctx: &Context, call: &ToolInvocation) -> Result<String, String> {
        let agent = &call.agent;
        if !self.logged_active(agent).map_err(|error| error.message)? {
            return Err(format!("{EXIT_PLAN_MODE} is only available in plan mode"));
        }
        let plan = call.arguments["plan"].as_str().unwrap_or_default();
        if !PLAN_HEADING.is_match(js_trim(plan)) {
            return Err(args_error(&[format!(
                "{EXIT_PLAN_MODE} requires a non-empty markdown plan starting with a # heading"
            )]));
        }
        let Some(questions) = user_questions(ctx) else {
            return Err("no user-questions channel is available to review the plan; ask the user to switch the session mode instead".into());
        };
        let request = json!([{
            "id": REVIEW_ID,
            "header": "Plan review",
            "question": "Approve this plan and leave plan mode?",
            "detail": plan,
            "options": [
                {"label": APPROVE_LABEL, "description": "Leave plan mode; the plan is carried out from the next step."},
                {"label": KEEP_PLANNING_LABEL, "description": "Stay in plan mode; feedback goes back to the model."},
            ],
            "intent": {"kind": "plan-review", "approve": APPROVE_LABEL, "callId": call.call_id},
        }]);
        let answer = match questions.ask(agent, request, call.signal.clone()).await {
            Ok(answer) => answer,
            // A dismissed review ends the user's say, not the tool
            // (`exec.concludeTurn()` has no Rust host equivalent yet).
            Err(failure) if failure.code.as_deref() == Some("ASK_CANCELLED") => {
                return Ok(render_exit(false));
            }
            Err(failure) => return Err(failure.message),
        };
        if self.disposed.load(Ordering::SeqCst) {
            return Err("the plan-mode service was reloaded while the plan was under review; present the plan again".into());
        }
        let items: Vec<&Value> = answer["answers"]
            .as_array()
            .into_iter()
            .flatten()
            .filter(|entry| entry["id"] == REVIEW_ID)
            .collect();
        let item = (items.len() == 1).then(|| items[0]);
        let approved = item.is_some_and(|item| {
            item["selected"].as_array().is_some_and(|selected| selected.len() == 1 && selected[0] == APPROVE_LABEL)
                && item.get("custom").is_none_or(Value::is_null)
        });
        if !approved {
            let feedback = item.and_then(|item| item["custom"].as_str()).unwrap_or_default();
            return Err(if feedback.is_empty() {
                "The user chose to keep planning; revise the plan and present it again.".into()
            } else {
                format!("The user chose to keep planning; their feedback: {feedback}")
            });
        }
        // Plan guidance stays for the rest of this tool batch; the silent
        // selection is appended at the next accepted in-turn pre-step.
        self.pending.lock().unwrap().insert(key(agent), Intent { active: false, narrate: false });
        Ok(render_exit(true))
    }
}

/// The exit tool's rendered `{ approved }` output.
fn render_exit(approved: bool) -> String {
    if approved {
        "Plan approved — plan mode exited; carry out the plan starting with your next step.".into()
    } else {
        "The user dismissed the plan review to reply in their own words; plan mode remains active.".into()
    }
}
>>>>
<<<<
        // The original also injects `tools` and `sessionProjections`.
        Inject::required(&["systemPrompt", "agents"])
====
        // The original also injects `sessionProjections`.
        Inject::required(&["tools", "systemPrompt", "agents"])
>>>>
<<<<
            pending: Mutex::default(),
        });
====
            pending: Mutex::default(),
            disposed: AtomicBool::new(false),
        });
        let closed = controller.clone();
        ctx.effect(move || closed.disposed.store(true, Ordering::SeqCst))?;
        let forget = Arc::downgrade(&controller);
        ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
            if let Some(controller) = forget.upgrade() {
                controller.pending.lock().unwrap().remove(&key(agent));
            }
        }))?;
>>>>
<<<<
        ctx.provide("planMode", controller, Some(Arc::new(Opaque)))?;
====
        let tools = ctx.get::<Tools>("tools").ok_or("tools service is unavailable")?;
        let exit = controller.clone();
        let exit_ctx = ctx.clone();
        tools.register(
            ctx,
            ToolDefinition {
                name: EXIT_PLAN_MODE.into(),
                description: EXIT_DESCRIPTION.into(),
                parameters: EXIT_PARAMETERS.clone(),
                defer_loading: false,
            },
            Some(Arc::new(FnTool(move |mut call: ToolInvocation| {
                let controller = exit.clone();
                let ctx = exit_ctx.clone();
                Box::pin(async move {
                    call.arguments = super::parse_arguments(&call.arguments);
                    let violations = validate_args(&EXIT_PARAMETERS, &call.arguments);
                    if !violations.is_empty() {
                        return tool_error(&args_error(&violations));
                    }
                    match controller.exit(&ctx, &call).await {
                        Ok(text) => tool_text(text),
                        Err(message) => tool_error(&message),
                    }
                }) as BoxFuture<'static, ToolOutcome>
            }))),
        )?;
        ctx.provide("planMode", controller, Some(Arc::new(Opaque)))?;
>>>>
