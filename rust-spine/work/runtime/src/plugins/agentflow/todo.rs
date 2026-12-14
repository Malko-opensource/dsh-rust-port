//! `@deepseek-ai/dsh-tool-todo` (packages/todo/tool-todo): the `todo_write`
//! whole-list tool, the `todos` projection and the optional stale-list
//! reminder (`reminder.ts`).
use super::interim_host::{
    session_of, ProjectionDefinition, ProjectionHandle, SessionProjections, SurfaceOp,
    ToolsAdmission,
};
use super::{
    js_len, json_string, safe_integer, text_block, tool_error,
    user_message, validate_args, OutputFnTool,
};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentPreStep, PreStep, PreStepDecision, PreStepNext};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolInvocation, ToolOutcome, Tools};
use crate::plugin_host::{BoxFuture, Context};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::sync::{Arc, LazyLock};

/// `TODO_WRITE_TOOL_NAME`.
pub const TODO_WRITE_TOOL_NAME: &str = "todo_write";
/// `DEFAULT_REMINDER_INTERVAL_STEPS`.
pub const DEFAULT_REMINDER_INTERVAL_STEPS: i64 = 64;
/// `DEFAULT_MAX_REMINDER_CHARS`.
pub const DEFAULT_MAX_REMINDER_CHARS: i64 = 16 * 1024;

const REMINDER_SOURCE_NAME: &str = "todo-reminder";
const REMINDER_SUFFIX: &str = "</system-reminder>";
const TRUNCATION_NOTICE: &str = "[todo items outside this excerpt omitted; rebuild or clear the list instead of guessing their contents]";

static REMINDER_PREFIX: LazyLock<String> = LazyLock::new(|| {
    [
        "<system-reminder>",
        &format!("An open task list has remained unchanged while the work continued. Reconcile it with actual progress before proceeding when the list is still useful. Invoke `{TODO_WRITE_TOOL_NAME}` with `todos` set to the entire replacement array: move finished work to `completed` as soon as it finishes, mark work currently underway `in_progress`, and leave later work `pending`. Rebuild the array when its items no longer match the task. If tracking adds no value, clear the recorded list with `todos: []`. Keep this maintenance note out of the response to the user."),
        "",
        "Current todo list:",
    ]
    .join("\n")
});

/// `MIN_REMINDER_CHARS`.
pub fn min_reminder_chars() -> usize {
    js_len(&[REMINDER_PREFIX.as_str(), TRUNCATION_NOTICE, REMINDER_SUFFIX].join("\n"))
}

const DESCRIPTION_HEAD: &str = "Record and update a task list to plan multi-step work and show progress; skip it for trivial single-step tasks. Add one todo per concrete step before you start. ";
const DESCRIPTION_PARALLEL: &str = "While work remains, keep the todos being worked on `in_progress`, several only when work runs in parallel. ";
const DESCRIPTION_SINGLE: &str = "While work remains, keep exactly one todo `in_progress`. ";
const DESCRIPTION_TAIL: &str = "Mark each todo `completed` as soon as it is done.";

/// `describe(allowParallel)`.
pub fn describe(allow_parallel: bool) -> String {
    format!(
        "{DESCRIPTION_HEAD}{}{DESCRIPTION_TAIL}",
        if allow_parallel {
            DESCRIPTION_PARALLEL
        } else {
            DESCRIPTION_SINGLE
        }
    )
}

static PARAMETERS: LazyLock<Value> = LazyLock::new(|| {
    json!({"type": "object", "properties": {"todos": {
        "type": "array",
        "description": "The COMPLETE task list, replacing any previous list.",
        "items": {"type": "object", "additionalProperties": false, "properties": {
            "content": {"type": "string", "description": "What the task is — a short imperative line."},
            "status": {"type": "string", "description": "pending (not started) | in_progress (now) | completed (done).", "enum": ["pending", "in_progress", "completed"]}
        }, "required": ["content", "status"]}
    }}, "required": ["todos"]})
});

/// One `TodoItem`: `(content, status)`.
pub type TodoItem = (String, String);

fn todo_json(todos: &[TodoItem]) -> Value {
    Value::Array(
        todos
            .iter()
            .map(|(content, status)| json!({"content": content, "status": status}))
            .collect(),
    )
}

fn todo_items(value: &Value) -> Vec<TodoItem> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .map(|item| {
            (
                item["content"].as_str().unwrap_or_default().to_owned(),
                item["status"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

/// `toTodoList(raw, allowParallel)`: the canonical list or ToolArgsError violations.
pub fn to_todo_list(raw: &Value, allow_parallel: bool) -> Result<Vec<TodoItem>, Vec<String>> {
    let mut todos = Vec::new();
    let mut seen = HashSet::new();
    let mut active = 0;
    for (index, (content, status)) in todo_items(raw).into_iter().enumerate() {
        let content = super::js_trim(&content).to_owned();
        if content.is_empty() {
            return Err(vec![format!("todos[{index}].content must be a non-empty string")]);
        }
        if !seen.insert(content.clone()) {
            return Err(vec![format!(
                "todos[{index}].content duplicates {}",
                json_string(&content)
            )]);
        }
        if status == "in_progress" {
            active += 1;
        }
        todos.push((content, status));
    }
    if !allow_parallel && active > 1 {
        return Err(vec![format!(
            "at most one task may be in_progress (got {active})"
        )]);
    }
    Ok(todos)
}

/// The `todos` projection fold.
pub fn apply_todos(state: Option<Value>, event: &Value) -> Option<Value> {
    match event["type"].as_str().unwrap_or_default() {
        "todo/write" => Some(event["data"]["todos"].clone()),
        "turn/start" => None,
        _ => state,
    }
}

/// `todoReminder` projection state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ReminderState {
    pub unfinished_todos: Option<Vec<TodoItem>>,
    pub assistant_messages_since_anchor: i64,
}

/// The `todoReminder` projection fold.
pub fn apply_reminder(mut state: ReminderState, event: &Value) -> ReminderState {
    match event["type"].as_str().unwrap_or_default() {
        "todo/write" => {
            let todos = todo_items(&event["data"]["todos"]);
            let unfinished = todos.iter().any(|(_, status)| status != "completed");
            ReminderState {
                unfinished_todos: unfinished.then_some(todos),
                assistant_messages_since_anchor: 0,
            }
        }
        "user/message" if event["data"]["source"]["kind"] == REMINDER_SOURCE_NAME => {
            state.assistant_messages_since_anchor = 0;
            state
        }
        "assistant/message" if state.unfinished_todos.is_some() => {
            state.assistant_messages_since_anchor += 1;
            state
        }
        _ => state,
    }
}

/// `renderReminder(todos, maxChars)`.
pub fn render_reminder(todos: &[TodoItem], max_chars: usize) -> String {
    let lines: Vec<String> = todos
        .iter()
        .enumerate()
        .map(|(index, (content, status))| {
            format!("{}. [{status}] {}", index + 1, json_string(content))
        })
        .collect();
    let mut complete = vec![REMINDER_PREFIX.clone()];
    complete.extend(lines.iter().cloned());
    complete.push(REMINDER_SUFFIX.into());
    let complete = complete.join("\n");
    if js_len(&complete) <= max_chars {
        return complete;
    }
    // `findIndex` is -1 when every todo is completed; `slice(0, -1)` then keeps all but the last.
    let first = todos.iter().position(|(_, status)| status != "completed");
    let (mut before, rest): (Vec<String>, Vec<String>) = match first {
        Some(index) => (lines[..index].to_vec(), lines[index..].to_vec()),
        None => (
            lines[..lines.len().saturating_sub(1)].to_vec(),
            lines[lines.len().saturating_sub(1)..].to_vec(),
        ),
    };
    let mut kept: std::collections::VecDeque<String> = Default::default();
    let mut chars = min_reminder_chars();
    let mut take = |line: &str, prepend: bool, kept: &mut std::collections::VecDeque<String>| {
        let line_chars = js_len(line) + 1;
        if chars + line_chars > max_chars {
            return false;
        }
        if prepend {
            kept.push_front(line.to_owned());
        } else {
            kept.push_back(line.to_owned());
        }
        chars += line_chars;
        true
    };
    if let Some(anchor) = rest.first() {
        if take(anchor, false, &mut kept) {
            if let Some(adjacent) = before.last().cloned() {
                if take(&adjacent, true, &mut kept) {
                    before.pop();
                } else {
                    before.clear();
                }
            }
            for line in &rest[1..] {
                if !take(line, false, &mut kept) {
                    break;
                }
            }
            for line in before.iter().rev() {
                if !take(line, true, &mut kept) {
                    break;
                }
            }
        }
    }
    let mut out = vec![REMINDER_PREFIX.clone()];
    out.extend(kept);
    out.push(TRUNCATION_NOTICE.into());
    out.push(REMINDER_SUFFIX.into());
    out.join("\n")
}

/// Resolved `todo_write` configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TodoConfig {
    pub allow_parallel: bool,
    pub reminder: Option<(i64, i64)>,
}

/// Validate the Schemastery config.
pub fn resolve_config(config: &Value) -> Result<TodoConfig, String> {
    let allow_parallel = config
        .get("allowParallelInProgress")
        .and_then(Value::as_bool)
        .ok_or("allowParallelInProgress must be a boolean")?;
    let reminder = config.get("reminder").cloned().unwrap_or(json!({}));
    let enabled = match reminder.get("enabled") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(flag)) => *flag,
        Some(_) => return Err("reminder.enabled must be a boolean".into()),
    };
    let integer = |key: &str, default: i64, min: i64| -> Result<i64, String> {
        match reminder.get(key) {
            None | Some(Value::Null) => Ok(default),
            Some(value) => safe_integer(value)
                .filter(|number| *number >= min)
                .ok_or_else(|| format!("reminder.{key} must be an integer of at least {min}")),
        }
    };
    let interval = integer("intervalSteps", DEFAULT_REMINDER_INTERVAL_STEPS, 1)?;
    let max_chars = integer(
        "maxReminderChars",
        DEFAULT_MAX_REMINDER_CHARS,
        min_reminder_chars() as i64,
    )?;
    Ok(TodoConfig {
        allow_parallel,
        reminder: enabled.then_some((interval, max_chars)),
    })
}

fn execute(call: &ToolInvocation, allow_parallel: bool) -> ToolOutcome {
    let arguments = super::parse_arguments(&call.arguments);
    let violations = validate_args(&PARAMETERS, &arguments);
    if !violations.is_empty() {
        return super::args_failure(&violations);
    }
    let todos = match to_todo_list(&arguments["todos"], allow_parallel) {
        Ok(todos) => todos,
        Err(violations) => return super::args_failure(&violations),
    };
    let appended = session_of(&call.agent).and_then(|session| {
        session.append(
            "todo/write",
            json!({"todos": todo_json(&todos)}),
            None,
            SurfaceOp::None,
        )
    });
    if let Err(error) = appended {
        return tool_error(&error);
    }
    let count = |status: &str| todos.iter().filter(|(_, s)| s == status).count();
    let value = json!({
        "todos": todo_json(&todos),
        "counts": {"pending": count("pending"), "inProgress": count("in_progress"), "completed": count("completed")},
    });
    super::tool_success(
        format!(
            "Updated todo list: {} pending, {} in progress, {} completed.",
            count("pending"),
            count("in_progress"),
            count("completed")
        ),
        value,
    )
}

struct TodoPlugin;

impl Plugin for TodoPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-tool-todo"
    }
    fn inject(&self) -> Inject {
        // The original also injects `sessionProjections` (interim_host seam).
        Inject::required(&["tools"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = resolve_config(&config)?;
        let _todos: ProjectionHandle<Option<Value>> =
            SessionProjections::register(ProjectionDefinition {
                key: "todos",
                init: || None,
                apply: apply_todos,
            });
        let tools = ctx.get::<Tools>("tools").ok_or("tools service is unavailable")?;
        let allow_parallel = config.allow_parallel;
        tools.register(
            ctx,
            ToolDefinition {
                name: TODO_WRITE_TOOL_NAME.into(),
                description: describe(allow_parallel),
                parameters: PARAMETERS.clone(),
                defer_loading: false,
            },
            Some(Arc::new(OutputFnTool(move |call: ToolInvocation| {
                let outcome = execute(&call, allow_parallel);
                Box::pin(async move { outcome }) as BoxFuture<'static, ToolOutcome>
            }, "todo_write".to_owned()))),
        )?;
        if let Some((interval, max_chars)) = config.reminder {
            let projection = Arc::new(SessionProjections::register(ProjectionDefinition {
                key: "todoReminder",
                init: ReminderState::default,
                apply: apply_reminder,
            }));
            let tools_ctx = ctx.clone();
            ctx.on_prepend::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
                let projection = projection.clone();
                let ctx = tools_ctx.clone();
                Box::pin(async move {
                    let decision = next().await?;
                    let PreStepDecision::Enter { mut messages } = decision else {
                        return Ok(decision);
                    };
                    if *input.signal.borrow()
                        || !ToolsAdmission::admitted(&ctx, TODO_WRITE_TOOL_NAME, &input.agent)
                    {
                        return Ok(PreStepDecision::Enter { messages });
                    }
                    let schedule = projection.state_of(&*session_of(&input.agent)?)?;
                    let Some(todos) = schedule.unfinished_todos else {
                        return Ok(PreStepDecision::Enter { messages });
                    };
                    if schedule.assistant_messages_since_anchor < interval {
                        return Ok(PreStepDecision::Enter { messages });
                    }
                    let text = render_reminder(&todos, max_chars as usize);
                    messages.push(user_message(
                        vec![text_block(text.clone())],
                        json!({
                            "kind": REMINDER_SOURCE_NAME,
                            "form": "snapshot",
                            "sections": [{"name": REMINDER_SOURCE_NAME, "text": text}],
                        }),
                    ));
                    Ok(PreStepDecision::Enter { messages })
                }) as BoxFuture<'static, Result<PreStepDecision, String>>
            }))?;
        }
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-tool-todo").then(|| Arc::new(TodoPlugin) as Arc<dyn Plugin>)
}
