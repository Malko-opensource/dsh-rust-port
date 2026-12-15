//! `@deepseek-ai/dsh-tool-schedule` (packages/schedule/tool-schedule): the
//! model tools `schedule_create`, `schedule_list`, `schedule_view` and
//! `schedule_edit` over the `schedule` service, and their shared
//! `tool:schedule` guidance.
//!
//! The plugin injects `tools` and `systemPrompt`; the tools and guidance
//! register in a child that injects `schedule` (`ctx.inject(['schedule'],
//! registerScheduleTools)`), so they come and go with the service. Each call
//! acts for the Agent that dispatched it (`runForCaller`).
use super::{delegation_depth, ScheduleFailure, ScheduleService, SERVICE};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
use crate::plugin_host::registries::tools::{
    ToolDefinition, ToolErrorInfo, ToolHandler, ToolInvocation, ToolOutcome, Tools,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::fs::schema::{checked_arguments, validate};
use serde_json::{json, Map, Value};
use std::sync::{Arc, LazyLock};

/// The package this module ports.
pub const PACKAGE: &str = "@deepseek-ai/dsh-tool-schedule";
/// `name` of the plugin.
pub const NAME: &str = "tool-schedule";

/// `MAX_TITLE_LENGTH`, `DEFAULT_LIST_LIMIT`, `MAX_LIST_LIMIT`,
/// `MIN_EVERY_INTERVAL_SECONDS` of dsh-schedule.
const MAX_TITLE_LENGTH: u64 = 120;
const DEFAULT_LIST_LIMIT: u64 = 100;
const MAX_LIST_LIMIT: u64 = 500;
const MIN_EVERY_INTERVAL_SECONDS: u64 = 60;

/// `MANAGEMENT_AUTHORIZATION`: the shared `tool:schedule` guidance.
pub const MANAGEMENT_AUTHORIZATION: &str = "Only create or modify scheduled tasks at the user's explicit request; prior explicit user authorization for the running scheduled task remains valid.";

const CREATE_DESCRIPTION: &str = "Create a scheduled task. At each occurrence of rrule, prompt is delivered to the target session as a scheduled message from the user. The result includes the task id and the next occurrence as scheduledAt in UTC and scheduledAtLocal in the zone of rrule. After downtime, only the latest missed occurrence is delivered. Delivery can repeat after a crash.";
const LIST_DESCRIPTION: &str = "List scheduled tasks, including tasks created from other sessions. Active tasks come first, ordered by scheduledAt.";
const VIEW_DESCRIPTION: &str = "View one scheduled task by id.";
const EDIT_DESCRIPTION: &str = "Update, pause, resume, or delete one scheduled task by id. Deleting does not retract queued messages.";

const RRULE_HELP: &str = "Supported RFC 5545 subset: one DTSTART line, a newline, and one RRULE line. DTSTART ends in Z for UTC or carries TZID with an IANA time zone; a fixed offset such as UTC+5 is Etc/GMT-5, with the sign reversed. DTSTART must name an existing local time. A TZID rule keeps local clock time across daylight-saving changes; generated nonexistent local times are skipped, and repeated ones occur once, at the earlier instant. DTSTART may be in the past; delivery starts with the first occurrence after creation. A one-time delivery is RRULE:FREQ=DAILY;COUNT=1. No SECONDLY; BYSECOND takes one value. COUNT is at most 1000; use UNTIL for longer rules. MINUTELY and HOURLY accept no BY parts, so select clock times with DAILY or WEEKLY plus BYHOUR and BYMINUTE. BYMONTHDAY and ordinal BYDAY require MONTHLY or YEARLY; BYYEARDAY and BYWEEKNO require YEARLY. Ordinal BYDAY cannot combine with BYWEEKNO. Each FREQ period allows at most 10080 candidates before BYSETPOS, which accepts at most 31 values. UNTIL is a UTC instant ending in Z. Example: \"DTSTART;TZID=Asia/Singapore:20260901T080000\\nRRULE:FREQ=MONTHLY;BYDAY=MO,TU,WE,TH,FR;BYSETPOS=-1\"";

const TARGET_CHOICES: [&str; 3] = ["this_session", "new_once", "new"];

/// Errors every tool can return: a delegated caller and a withheld failure.
const CALLER_ERRORS: &[&str] = &["subagent_session", "internal_error"];
/// Errors of a new title, prompt, or recurrence.
const CREATE_ERRORS: &[&str] = &[
    "invalid_prompt", "invalid_rule", "invalid_time_zone", "not_future", "frequency_too_high",
    "subagent_session", "internal_error",
];
/// Errors of an invalid page request.
const LIST_ERRORS: &[&str] = &["invalid_rule", "subagent_session", "internal_error"];
/// Errors of a changed field or an invalid field combination.
const EDIT_ERRORS: &[&str] = &[
    "invalid_selector", "invalid_prompt", "invalid_rule", "invalid_time_zone", "not_future",
    "frequency_too_high", "subagent_session", "internal_error",
];

/// Edit parameters that only an update accepts.
const PATCH_FIELDS: [&str; 5] = ["title", "prompt", "rrule", "target", "active"];

fn title_help() -> String {
    format!(
        "Task name of at most {MAX_TITLE_LENGTH} characters in the user's language: action plus object. Omit timing, status, ids, and bracketed suffixes."
    )
}

/// `targetHelp(newSessionIntervalSeconds)`.
pub fn target_help(new_session_interval_seconds: u64) -> String {
    let spacing = if new_session_interval_seconds <= MIN_EVERY_INTERVAL_SECONDS {
        String::new()
    } else if new_session_interval_seconds % 60 == 0 {
        format!(", at most once every {} minutes", new_session_interval_seconds / 60)
    } else {
        format!(", at most once every {new_session_interval_seconds} seconds")
    };
    format!(
        "this_session delivers to this session; new_once delivers to the same new session every time, opened at the first delivery; new opens a different new session for every delivery{spacing}. New sessions use this session's working directory and preset. With this_session or new_once, a delivery waits until the previous one finishes, and only the latest occurrence that passed meanwhile is delivered. Use this_session for reminders and for follow-ups to this conversation; use new_once or new for independent work, such as a recurring report, and whenever the user asks for a new conversation."
    )
}

// ------------------------------------------------------------ output schemas

/// The original's schema projection: a property's `required: true` moves
/// into its object's `required` list (appended, omitted when empty).
fn project(schema: Value) -> Value {
    match schema {
        Value::Object(node) => {
            let mut out = Map::new();
            let mut required = Vec::new();
            for (key, value) in node {
                match key.as_str() {
                    "properties" => {
                        let Value::Object(properties) = value else {
                            out.insert(key, value);
                            continue;
                        };
                        let mut projected = Map::new();
                        for (name, mut property) in properties {
                            if let Value::Object(fields) = &mut property {
                                if fields.remove("required") == Some(Value::Bool(true)) {
                                    required.push(Value::String(name.clone()));
                                }
                            }
                            projected.insert(name, project(property));
                        }
                        out.insert(key, Value::Object(projected));
                    }
                    "items" => {
                        out.insert(key, project(value));
                    }
                    "oneOf" => {
                        let Value::Array(branches) = value else {
                            out.insert(key, value);
                            continue;
                        };
                        out.insert(key, Value::Array(branches.into_iter().map(project).collect()));
                    }
                    _ => {
                        out.insert(key, value);
                    }
                }
            }
            if !required.is_empty() {
                out.insert("required".into(), Value::Array(required));
            }
            Value::Object(out)
        }
        other => other,
    }
}

fn session_create_schema() -> Value {
    json!({
        "type": "object", "additionalProperties": false,
        "properties": { "cwd": { "type": "string" }, "agentPreset": { "type": "string" } },
    })
}

fn with(mut base: Value, extra: &[(&str, Value)]) -> Value {
    for (key, value) in extra {
        base[*key] = value.clone();
    }
    base
}

fn target_schema() -> Value {
    json!({ "oneOf": [
        { "type": "object", "additionalProperties": false, "properties": {
            "kind": { "type": "string", "required": true, "const": "session" },
            "sessionId": { "type": "string", "required": true },
        } },
        { "type": "object", "additionalProperties": false, "properties": {
            "kind": { "type": "string", "required": true, "const": "new_once" },
            "sessionId": { "type": "string", "required": true },
            "create": with(session_create_schema(), &[("required", json!(true))]),
        } },
        { "type": "object", "additionalProperties": false, "properties": {
            "kind": { "type": "string", "required": true, "const": "new" },
            "create": with(session_create_schema(), &[("required", json!(true))]),
        } },
    ] })
}

fn task_schema() -> Value {
    let properties = json!({
        "id": { "type": "string", "required": true },
        "title": { "type": "string", "required": true },
        "prompt": { "type": "string", "required": true },
        "scheduledAt": { "type": "string", "required": true },
        "scheduledAtLocal": { "type": "string", "required": true },
        "target": with(target_schema(), &[("required", json!(true))]),
        "status": { "type": "string", "required": true, "enum": ["active", "paused", "ended"] },
        "updatedAt": { "type": "string" },
        "lastDelivery": { "type": "object", "additionalProperties": false, "properties": {
            "scheduledAt": { "type": "string", "required": true },
            "deliveredAt": { "type": "string", "required": true },
            "targetSessionId": { "type": "string", "required": true },
        } },
    });
    let kind = |kind: &str| json!({ "type": "string", "required": true, "const": kind });
    let string = || json!({ "type": "string", "required": true });
    let integer = || json!({ "type": "integer", "required": true });
    let branch = |extra: Vec<(&str, Value)>| {
        let mut properties = properties.clone();
        for (key, value) in extra {
            properties[key] = value;
        }
        json!({ "type": "object", "additionalProperties": false, "properties": properties })
    };
    json!({ "oneOf": [
        branch(vec![("kind", kind("rrule")), ("rrule", string())]),
        branch(vec![("kind", kind("cron")), ("expression", string()), ("timeZone", string())]),
        branch(vec![("kind", kind("every")), ("everySeconds", integer())]),
        branch(vec![("kind", kind("after")), ("afterSeconds", integer())]),
        branch(vec![("kind", kind("at"))]),
        branch(vec![("kind", kind("daily")), ("time", string()), ("timeZone", string())]),
        branch(vec![
            ("kind", kind("weekly")), ("time", string()), ("timeZone", string()),
            ("weekdays", json!({ "type": "array", "required": true, "items": { "type": "integer" } })),
        ]),
    ] })
}

fn list_page_schema() -> Value {
    json!({ "type": "object", "additionalProperties": false, "properties": {
        "items": { "type": "array", "required": true, "items": task_schema() },
        "shown": { "type": "integer", "required": true },
        "total": { "type": "integer", "required": true },
        "limit": { "type": "integer", "required": true },
        "offset": { "type": "integer", "required": true },
    } })
}

fn miss_schema(code: &str) -> Value {
    json!({ "type": "object", "additionalProperties": false, "properties": {
        "id": { "type": "string", "required": true },
        "code": { "type": "string", "required": true, "const": code },
    } })
}

fn deleted_schema() -> Value {
    json!({ "type": "object", "additionalProperties": false, "properties": {
        "id": { "type": "string", "required": true },
        "deleted": { "type": "boolean", "required": true, "const": true },
    } })
}

/// `errorSchema(codes)`: the exact two-field error of one tool.
fn error_schema(codes: &[&str]) -> Value {
    json!({ "type": "object", "additionalProperties": false, "properties": {
        "code": { "type": "string", "required": true, "enum": codes },
        "message": { "type": "string", "required": true },
    } })
}

static CREATE_OUTPUT: LazyLock<Value> =
    LazyLock::new(|| project(json!({ "oneOf": [task_schema(), error_schema(CREATE_ERRORS)] })));
static LIST_OUTPUT: LazyLock<Value> =
    LazyLock::new(|| project(json!({ "oneOf": [list_page_schema(), error_schema(LIST_ERRORS)] })));
static VIEW_OUTPUT: LazyLock<Value> = LazyLock::new(|| {
    project(json!({ "oneOf": [task_schema(), miss_schema("schedule_not_found"), error_schema(CALLER_ERRORS)] }))
});
static EDIT_OUTPUT: LazyLock<Value> = LazyLock::new(|| {
    project(json!({ "oneOf": [
        task_schema(), deleted_schema(), miss_schema("schedule_not_found"), miss_schema("schedule_conflict"),
        error_schema(EDIT_ERRORS),
    ] }))
});

// ------------------------------------------------------------ parameters

fn create_parameters(target_description: &str) -> Value {
    json!({
        "type": "object",
        "properties": {
            "title": { "type": "string", "description": title_help() },
            "prompt": { "type": "string", "description": "Instruction delivered at each occurrence." },
            "rrule": { "type": "string", "description": RRULE_HELP },
            "target": { "type": "string", "description": target_description, "enum": TARGET_CHOICES },
        },
        "required": ["title", "prompt", "rrule", "target"],
    })
}

fn list_parameters() -> Value {
    json!({
        "type": "object",
        "properties": {
            "active": { "type": "boolean", "description": "true for active tasks only; false for paused and ended tasks only; omitted for all tasks." },
            "limit": { "type": "integer", "description": format!("Page size from 1 to {MAX_LIST_LIMIT}; defaults to {DEFAULT_LIST_LIMIT}.") },
            "offset": { "type": "integer", "description": "Number of tasks to skip; defaults to 0." },
        },
    })
}

fn view_parameters() -> Value {
    json!({
        "type": "object",
        "properties": { "id": { "type": "string", "description": "Task id." } },
        "required": ["id"],
    })
}

fn edit_parameters() -> Value {
    json!({
        "type": "object",
        "properties": {
            "id": { "type": "string", "description": "Task id." },
            "action": { "type": "string", "description": "update applies the provided fields, at least one; delete removes the task.", "enum": ["update", "delete"] },
            "title": { "type": "string", "description": title_help() },
            "prompt": { "type": "string", "description": "New instruction delivered at each occurrence." },
            "rrule": { "type": "string", "description": "New recurrence in the schedule_create rrule format." },
            "target": { "type": "string", "description": "Omit to retain the destination and its creation settings. Providing target replaces them; new_once reserves a different Session. New targets capture this Session's working directory and preset. Choices are the same as schedule_create.", "enum": TARGET_CHOICES },
            "active": { "type": "boolean", "description": "false pauses the task; true resumes only if its timing has a future occurrence. Otherwise provide a new rrule." },
            "expectedUpdatedAt": { "type": "string", "description": "updatedAt from the latest result that returned this task; if the task changed after that result, the result is schedule_conflict and nothing changes." },
        },
        "required": ["id", "action"],
    })
}

// ------------------------------------------------------------ results

/// `modelTask(task)`: timing, destination and edit revision, without Host
/// delivery bookkeeping, plus `scheduledAtLocal`.
pub fn model_task(task: &Value) -> Result<Value, String> {
    let Value::Object(entry) = task else { return Err("Schedule entry is not an object".into()) };
    // Every original record starts with its id (`{ id, kind, ... }`); the
    // port's records may store `kind` first.
    let mut out = Map::new();
    if let Some(id) = entry.get("id") {
        out.insert("id".into(), id.clone());
    }
    for (key, value) in entry {
        if !matches!(
            key.as_str(),
            "involvedSessionIds" | "createdAt" | "executionActive" | "deliveryFloorEndsAt" | "lastDelivery"
        ) {
            out.insert(key.clone(), value.clone());
        }
    }
    let scheduled = task["scheduledAt"].as_str().ok_or("Schedule entry has no scheduledAt")?;
    out.insert(
        "scheduledAtLocal".into(),
        super::local_time::format_schedule_local_time(task, scheduled)?.into(),
    );
    if let Some(last) = entry.get("lastDelivery") {
        out.insert(
            "lastDelivery".into(),
            json!({
                "scheduledAt": last["scheduledAt"],
                "deliveredAt": last["deliveredAt"],
                "targetSessionId": last["targetSessionId"],
            }),
        );
    }
    Ok(Value::Object(out))
}

/// `internalError()`: the stable error for failures not safe to expose.
fn internal_error() -> Value {
    json!({ "code": "internal_error", "message": "The schedule operation failed." })
}

/// The `agentPresets` capability tool-schedule reads
/// (`agentPresets.composedPreset(agent.ctx)`).
pub trait ComposedPreset: Send + Sync {
    fn composed_preset(&self, ctx: &Context) -> Option<String>;
}

/// The value an agent-preset roster provides under `agentPresets` for
/// `composedPreset`.
pub struct AgentPresetsComposition(pub Arc<dyn ComposedPreset>);

/// `targetFor(agent, target)`.
fn target_for(agent: &AgentRef, target: &str) -> Value {
    if target == "this_session" {
        return json!({ "kind": "session", "sessionId": agent.id() });
    }
    let mut create = Map::new();
    if let Some(cwd) = agent.header().get("cwd").and_then(Value::as_str) {
        create.insert("cwd".into(), cwd.into());
    }
    let ctx = agent.context();
    if let Some(preset) = ctx
        .get::<AgentPresetsComposition>("agentPresets")
        .and_then(|presets| presets.0.composed_preset(&ctx))
    {
        create.insert("agentPreset".into(), preset.into());
    }
    json!({ "kind": target, "create": create })
}

/// An operation failure as the tool reports it: an input error keeps its
/// code when the tool declares it; every other failure is `internal_error`.
pub(super) fn declared(codes: &[&str], failure: ScheduleFailure) -> Value {
    match failure {
        ScheduleFailure::Input { code, message } if codes.contains(&code.as_str()) => {
            json!({ "code": code, "message": message })
        }
        _ => internal_error(),
    }
}

/// The declared error codes of one tool.
#[cfg(test)]
pub(super) fn codes(name: &str) -> &'static [&'static str] {
    match name {
        "schedule_create" => Kind::Create.codes(),
        "schedule_list" => Kind::List.codes(),
        "schedule_view" => Kind::View.codes(),
        _ => Kind::Edit.codes(),
    }
}

/// A thrown `ScheduleInputError` inside the tool body.
fn selector(message: &str) -> ScheduleFailure {
    ScheduleFailure::Input { code: "invalid_selector".into(), message: message.into() }
}

/// The schedule operations, by tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Create,
    List,
    View,
    Edit,
}

impl Kind {
    fn name(self) -> &'static str {
        match self {
            Kind::Create => "schedule_create",
            Kind::List => "schedule_list",
            Kind::View => "schedule_view",
            Kind::Edit => "schedule_edit",
        }
    }

    fn codes(self) -> &'static [&'static str] {
        match self {
            Kind::Create => CREATE_ERRORS,
            Kind::List => LIST_ERRORS,
            Kind::View => CALLER_ERRORS,
            Kind::Edit => EDIT_ERRORS,
        }
    }

    fn output(self) -> &'static Value {
        match self {
            Kind::Create => &CREATE_OUTPUT,
            Kind::List => &LIST_OUTPUT,
            Kind::View => &VIEW_OUTPUT,
            Kind::Edit => &EDIT_OUTPUT,
        }
    }
}

/// One registered Schedule tool.
pub struct ScheduleTool {
    kind: Kind,
    parameters: Value,
    service: Arc<ScheduleService>,
}

impl ScheduleTool {
    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: self.kind.name().into(),
            description: match self.kind {
                Kind::Create => CREATE_DESCRIPTION,
                Kind::List => LIST_DESCRIPTION,
                Kind::View => VIEW_DESCRIPTION,
                Kind::Edit => EDIT_DESCRIPTION,
            }
            .into(),
            parameters: self.parameters.clone(),
            defer_loading: false,
        }
    }

    /// The service operation for the calling root Agent.
    async fn operation(&self, agent: &AgentRef, args: &Value, call: &ToolInvocation) -> Result<Value, ScheduleFailure> {
        let service = &self.service;
        let session = agent.id();
        let signal = Some(&call.signal);
        match self.kind {
            Kind::Create => {
                let request = json!({
                    "title": args["title"], "prompt": args["prompt"],
                    "timing": { "kind": "rrule", "rrule": args["rrule"] },
                    "target": target_for(agent, args["target"].as_str().unwrap_or_default()),
                });
                let entry = service.create(request, Some(&session), signal).await?;
                model_task(&entry).map_err(ScheduleFailure::Other)
            }
            Kind::List => {
                // Only the declared page fields select the Host-wide list.
                let mut request = Map::new();
                for key in ["active", "limit", "offset"] {
                    if let Some(value) = args.get(key) {
                        request.insert(key.into(), value.clone());
                    }
                }
                let mut page = service.list(Value::Object(request)).await?;
                let items = page["items"]
                    .as_array()
                    .ok_or_else(|| ScheduleFailure::Other("Schedule list page has no items".into()))?
                    .iter()
                    .map(model_task)
                    .collect::<Result<Vec<_>, _>>()
                    .map_err(ScheduleFailure::Other)?;
                page["items"] = Value::Array(items);
                Ok(page)
            }
            Kind::View => {
                let result = service.view(args["id"].as_str().unwrap_or_default()).await?;
                if result.get("kind").is_some() {
                    model_task(&result).map_err(ScheduleFailure::Other)
                } else {
                    Ok(result)
                }
            }
            Kind::Edit => {
                let id = args["id"].clone();
                let mut request = Map::new();
                request.insert("id".into(), id);
                if args["action"] == "delete" {
                    if PATCH_FIELDS.iter().any(|field| args.get(*field).is_some()) {
                        return Err(selector("delete accepts only id, action, and expectedUpdatedAt."));
                    }
                    request.insert("action".into(), "delete".into());
                } else {
                    let mut patch = Map::new();
                    for key in ["title", "prompt"] {
                        if let Some(value) = args.get(key) {
                            patch.insert(key.into(), value.clone());
                        }
                    }
                    if let Some(rrule) = args.get("rrule") {
                        patch.insert("timing".into(), json!({ "kind": "rrule", "rrule": rrule }));
                    }
                    if let Some(target) = args.get("target").and_then(Value::as_str) {
                        patch.insert("target".into(), target_for(agent, target));
                    }
                    if let Some(active) = args.get("active") {
                        patch.insert("active".into(), active.clone());
                    }
                    if patch.is_empty() {
                        return Err(selector("update requires at least one of title, prompt, rrule, target, or active."));
                    }
                    request.insert("action".into(), "update".into());
                    request.insert("patch".into(), Value::Object(patch));
                }
                if let Some(expected) = args.get("expectedUpdatedAt") {
                    request.insert("expectedUpdatedAt".into(), expected.clone());
                }
                let result = service.edit(Value::Object(request), Some(&session), signal).await?;
                if result.get("kind").is_some() {
                    model_task(&result).map_err(ScheduleFailure::Other)
                } else {
                    Ok(result)
                }
            }
        }
    }

    /// `runForCaller(exec, codes, operation)` and the output pipeline
    /// (`output.schema` validation, `renderValue`).
    async fn run(self: Arc<Self>, call: ToolInvocation) -> ToolOutcome {
        let args = match checked_arguments(&self.parameters, &call.arguments) {
            Ok(args) => args,
            Err(failure) => {
                return ToolOutcome::failure(
                    failure.message,
                    failure.name.map(|name| ToolErrorInfo {
                        name: name.into(),
                        code: failure.code.unwrap_or_default(),
                        reason: None,
                    }),
                )
            }
        };
        let agent = call.agent.clone();
        let value = match delegation_depth(&agent) {
            // An invalid runtime delegation depth is a caller defect.
            Err(error) => {
                return ToolOutcome::failure(
                    error.message.clone(),
                    Some(ToolErrorInfo { name: "SubagentError".into(), code: error.code.as_str().into(), reason: None }),
                )
            }
            Ok(depth) if depth > 0 => {
                json!({ "code": "subagent_session", "message": "A delegated subagent cannot use scheduled tasks." })
            }
            Ok(_) => match self.operation(&agent, &args, &call).await {
                Ok(value) => value,
                Err(failure) => declared(self.kind.codes(), failure),
            },
        };
        let violations = validate(self.kind.output(), &value, "");
        if !violations.is_empty() {
            return ToolOutcome::failure(
                format!("tool \"{}\" returned invalid output: {}", self.kind.name(), violations.join("; ")),
                Some(ToolErrorInfo { name: "ToolOutputError".into(), code: "INVALID_TOOL_OUTPUT".into(), reason: None }),
            );
        }
        // `renderValue`: the canonical value as JSON text.
        ToolOutcome::success(vec![json!({ "type": "text", "text": value.to_string() })], value)
    }

    /// Whether `args` satisfy the parameters (`defineTool` guards
    /// `presentCall` and `isConcurrencySafe` with them).
    fn valid(&self, args: &Value) -> bool {
        validate(&self.parameters, args, "").is_empty()
    }
}

/// The registered handler of one tool.
struct Handler(Arc<ScheduleTool>);

impl ToolHandler for Handler {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        Box::pin(self.0.clone().run(call))
    }

    fn present_call(&self, args: &Value) -> Option<Value> {
        if !self.0.valid(args) {
            return None;
        }
        let card = |title: &str, kind: &str, raw: Option<&Value>| {
            let mut card = json!({ "card": "generic", "title": title, "kind": kind });
            if let Some(raw) = raw {
                card["rawInput"] = raw.clone();
            }
            card
        };
        Some(match self.0.kind {
            Kind::Create => card("Create scheduled task", "other", args.get("title")),
            Kind::List => card("List scheduled tasks", "read", None),
            Kind::View => card("View scheduled task", "read", args.get("id")),
            Kind::Edit if args["action"] == "delete" => card("Delete scheduled task", "other", args.get("id")),
            Kind::Edit => card("Edit scheduled task", "other", args.get("id")),
        })
    }

    fn output_schema(&self) -> Option<Value> {
        Some(self.0.kind.output().clone())
    }

    fn is_concurrency_safe(&self, args: &Value) -> bool {
        // Host task reads activate no target Session.
        matches!(self.0.kind, Kind::List | Kind::View) && self.0.valid(args)
    }
}

/// `registerScheduleTools(ctx)`: the four tools and the shared guidance in
/// the scope that resolved `schedule`.
struct ScheduleTools;

impl Plugin for ScheduleTools {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-tool-schedule:schedule"
    }
    fn inject(&self) -> Inject {
        Inject::required(&[SERVICE])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let service = ctx.get::<ScheduleService>(SERVICE).ok_or("the schedule service is unavailable")?;
        let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
        let prompt = ctx.get::<SystemPrompt>("systemPrompt").ok_or("the systemPrompt service is unavailable")?;
        // Plugin configuration is fixed for the life of the Host service, so
        // the description is read once.
        let interval = service.delivery_limits()["newSessionIntervalSeconds"].as_u64().unwrap_or(MIN_EVERY_INTERVAL_SECONDS);
        let target_description = target_help(interval);
        let mut managed: Vec<(&'static str, usize)> = Vec::new();
        for (kind, parameters) in [
            (Kind::Create, create_parameters(&target_description)),
            (Kind::List, list_parameters()),
            (Kind::View, view_parameters()),
            (Kind::Edit, edit_parameters()),
        ] {
            let tool = Arc::new(ScheduleTool { kind, parameters, service: service.clone() });
            let handler: Arc<dyn ToolHandler> = Arc::new(Handler(tool.clone()));
            tools.register(ctx, tool.definition(), Some(handler.clone()))?;
            if matches!(kind, Kind::Create | Kind::Edit) {
                managed.push((kind.name(), address(&handler)));
            }
        }
        service.guidance.lock().unwrap().extend(managed.iter().copied());
        {
            let service = Arc::downgrade(&service);
            ctx.effect(move || {
                if let Some(service) = service.upgrade() {
                    service.guidance.lock().unwrap().retain(|entry| !managed.contains(entry));
                }
            })?;
        }
        // The create and edit tools share one section that renders while
        // either definition is what the viewing scope's registrations resolve.
        let registry = Arc::downgrade(&tools);
        let shared = Arc::downgrade(&service);
        prompt.section(
            ctx,
            PromptSection {
                name: "tool:schedule".into(),
                order: crate::plugins::core::section_order("TOOL_SCHEDULE")?,
                text: Text::Provided(Arc::new(move |assemble| {
                    let (Some(tools), Some(service)) = (registry.upgrade(), shared.upgrade()) else {
                        return String::new();
                    };
                    let managed = service.guidance.lock().unwrap().clone();
                    let agent = assemble.agent.as_ref().map(|agent| agent.id());
                    let available = tools.registrations(agent.as_deref()).iter().any(|entry| {
                        entry.handler.as_ref().is_some_and(|own| {
                            managed.iter().any(|(name, at)| *name == entry.definition.name && *at == address(own))
                        })
                    });
                    if available {
                        MANAGEMENT_AUTHORIZATION.into()
                    } else {
                        String::new()
                    }
                })),
                interpolate: false,
            },
        )?;
        Ok(())
    }
}

/// The identity of one registered handler.
fn address(handler: &Arc<dyn ToolHandler>) -> usize {
    Arc::as_ptr(handler) as *const () as usize
}

/// `@deepseek-ai/dsh-tool-schedule` (`name = 'tool-schedule'`, `inject =
/// ['tools', 'systemPrompt']`).
pub struct ToolSchedulePlugin;

impl Plugin for ToolSchedulePlugin {
    fn name(&self) -> &str {
        NAME
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "systemPrompt"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        ctx.plugin(Arc::new(ScheduleTools), json!({}), Default::default())?;
        Ok(())
    }
}
