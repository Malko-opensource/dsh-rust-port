//! `@deepseek-ai/dsh-tool-ask-user` (packages/interaction/tool-ask-user,
//! original 841f76d): the model-facing `ask_user_question` tool over the
//! `userQuestions` service (`name = 'tool-ask-user'`, `inject = ['tools',
//! 'userQuestions']`). The Cordis row selects the blocking legacy tool
//! (default) or the opt-in timed tool (`mode: timed`, default wait
//! `timeout` seconds). Neither declares a card, a concurrency verdict or a
//! prompt section.
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::tools::{
    ToolDefinition, ToolErrorInfo, ToolHandler, ToolInvocation, ToolOutcome, Tools,
};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::fs::schema::{checked_arguments, validate};
use crate::plugins::permissions::user_questions::{
    AskUserQuestionAnswer, AskUserQuestionItem, AskUserQuestionOption, AskUserQuestionRequest, FailureKind,
    QuestionError, QuestionWait, TimedUserQuestionResult, UserQuestionService,
};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::sync::Arc;

pub const PACKAGE: &str = "@deepseek-ai/dsh-tool-ask-user";
const NAME: &str = "tool-ask-user";
const TOOL: &str = "ask_user_question";
/// The Config declaration `plugin_config` resolves the row against.
const CONFIG_SOURCE: (&str, &str) = ("packages/interaction/tool-ask-user/src/index.ts", "Config");

/// `skippedAnswerGuidance`, shared by both descriptions.
pub const SKIPPED_ANSWER_GUIDANCE: &str = "An answer item with empty selected and no custom means the user skipped that question: continue without it, do not ask it again, and do not treat the skip as permission.";

fn legacy_description() -> String {
    format!("Ask the user a concise question when you need confirmation, a choice, or missing information before proceeding. {SKIPPED_ANSWER_GUIDANCE}")
}

fn timed_description() -> String {
    format!(
        "Ask brief, direct, self-contained questions about missing information, preferences, or decisions. Use user-facing terms; assume no knowledge of background work or internal names. Use distinct stable question IDs. {SKIPPED_ANSWER_GUIDANCE} A pending result instead means no answer batch arrived before the timeout and the user can still answer."
    )
}

/// The `message` of a pending timed result.
pub const PENDING_NOTICE: &str = "No answer batch arrived before the timeout. This is pending, not a skipped answer. Continue useful independent work. The user can still answer; their reply will be a user message identified as answer_to_pending_question with this callId and the original questions. Do not treat this as permission.";

/// The projected question schema both tools share.
fn questions_parameter(description: &str) -> Value {
    json!({
        "type": "array",
        "description": description,
        "items": {
            "type": "object",
            "additionalProperties": true,
            "properties": {
                "id": { "type": "string", "description": "Stable id for this question; echoed in the answer." },
                "question": { "type": "string", "description": "The specific question to ask the user." },
                "header": {
                    "type": "string",
                    "description": "Optional short heading for the question, such as \"Confirm\" or \"Choose Mode\"."
                },
                "options": {
                    "type": "array",
                    "description": "Optional choices to show the user. If you recommend one, put it first and append \"(Recommended)\" to that label.",
                    "items": {
                        "type": "object",
                        "additionalProperties": true,
                        "properties": {
                            "label": { "type": "string", "description": "Short user-facing option label." },
                            "description": { "type": "string", "description": "One sentence explaining the tradeoff or impact." }
                        },
                        "required": ["label"]
                    }
                },
                "multi_select": {
                    "type": "boolean",
                    "description": "Whether the user may select more than one option. Defaults to false."
                }
            },
            "required": ["id", "question"]
        }
    })
}

fn legacy_parameters() -> Value {
    json!({
        "type": "object",
        "properties": { "questions": questions_parameter("Questions to ask the user before continuing.") },
        "required": ["questions"]
    })
}

fn timed_parameters(default_timeout: i64) -> Value {
    json!({
        "type": "object",
        "properties": {
            "questions": questions_parameter("Questions to ask the user."),
            // The `userQuestions` projection reads this parameter's presence
            // out of the logged request header (TIMED_WAIT_PARAMETER).
            "timeout": {
                "type": "integer",
                "description": format!("Wait seconds for the entire batch (default {default_timeout}); omit unless the user specifies a duration. Use -1 only when an answer is required before proceeding.")
            }
        },
        "required": ["questions"]
    })
}

fn legacy_output() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "answers": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "id": { "type": "string" },
                        "selected": { "type": "array", "items": { "type": "string" } },
                        "custom": { "type": "string" }
                    },
                    "required": ["id", "selected"]
                }
            }
        },
        "required": ["answers"]
    })
}

fn timed_output() -> Value {
    json!({
        "oneOf": [
            {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "pending": {
                        "type": "boolean",
                        "description": "True when the foreground wait expired before the user submitted an answer batch. The questions remain answerable; this is not a skipped answer.",
                        "enum": [true]
                    },
                    "callId": { "type": "string", "description": "Tool call whose unanswered questions remain pending." },
                    "message": { "type": "string", "description": "How to continue while the questions stay answerable." }
                },
                "required": ["pending", "callId", "message"]
            },
            {
                "type": "object",
                "additionalProperties": false,
                "properties": {
                    "answers": {
                        "type": "array",
                        "description": "Submitted answer batch with one item per question. A skipped question has empty selected and no custom; unlike pending, the user has completed the batch.",
                        "items": {
                            "type": "object",
                            "additionalProperties": false,
                            "properties": {
                                "id": { "type": "string", "description": "Stable question id echoed from the request." },
                                "selected": {
                                    "type": "array",
                                    "description": "Selected option labels. Empty with no custom means the user explicitly skipped this question.",
                                    "items": { "type": "string" }
                                },
                                "custom": { "type": "string", "description": "Optional free-form answer; omitted for a skipped question." }
                            },
                            "required": ["id", "selected"]
                        }
                    }
                },
                "required": ["answers"]
            }
        ]
    })
}

/// The resolved Cordis row (`Config`).
#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    Legacy,
    /// Default foreground wait in seconds (`-1`: wait indefinitely).
    Timed(i64),
}

/// `Config(row)`: Schemastery's defaults and checks for `mode` and `timeout`.
pub fn resolve_config(config: &Value) -> Result<Mode, String> {
    let input = (!config.is_null()).then_some(config);
    let resolved = crate::plugin_config::resolve(CONFIG_SOURCE.0, CONFIG_SOURCE.1, input)?.unwrap_or_default();
    if resolved["mode"] == "timed" {
        let timeout = resolved["timeout"].as_f64().unwrap_or(120.0);
        Ok(Mode::Timed(timeout as i64))
    } else {
        Ok(Mode::Legacy)
    }
}

/// `validateTimeout(timeout)`.
fn validate_timeout(timeout: &Value) -> Result<i64, String> {
    let value = timeout.as_f64().unwrap_or(f64::NAN);
    if value != -1.0 && (value.fract() != 0.0 || !(1.0..=2_147_483.0).contains(&value)) {
        return Err("timeout must be -1 or a positive integer up to 2147483 seconds".into());
    }
    Ok(value as i64)
}

/// `validateQuestionIds(questions)`.
fn validate_question_ids(questions: &[Value]) -> Result<(), String> {
    let mut ids = HashSet::new();
    for question in questions {
        let id = question["id"].as_str().unwrap_or_default();
        if !ids.insert(id.to_owned()) {
            return Err(format!(
                "question id {} must be unique within this call",
                serde_json::to_string(id).unwrap_or_default()
            ));
        }
    }
    Ok(())
}

/// Translate the model's (validated) questions into the service request
/// items: `multi_select` becomes `multiSelect`; other question fields are
/// dropped, as the original drops them.
fn question_items(questions: &[Value]) -> Vec<AskUserQuestionItem> {
    questions
        .iter()
        .map(|question| {
            let mut item = AskUserQuestionItem::new(
                question["id"].as_str().unwrap_or_default(),
                question["question"].as_str().unwrap_or_default(),
            );
            item.header = question["header"].as_str().map(str::to_owned);
            item.options = question["options"].as_array().map(|options| {
                options
                    .iter()
                    .map(|option| AskUserQuestionOption {
                        label: option["label"].as_str().unwrap_or_default().to_owned(),
                        description: option["description"].as_str().map(str::to_owned),
                    })
                    .collect()
            });
            item.multi_select = question["multi_select"].as_bool();
            item
        })
        .collect()
}

/// `answerResult(result)`: the detached model-facing answer batch.
fn answer_value(answer: &AskUserQuestionAnswer) -> Value {
    let answers: Vec<Value> = answer
        .answers
        .iter()
        .map(|item| {
            let mut out = Map::new();
            out.insert("id".into(), Value::String(item.id.clone()));
            out.insert("selected".into(), json!(item.selected));
            if let Some(custom) = &item.custom {
                out.insert("custom".into(), Value::String(custom.clone()));
            }
            Value::Object(out)
        })
        .collect();
    json!({ "answers": answers })
}

/// A thrown error as the tool pipeline reports it: the message text, plus
/// `{ name, code }` for a coded `HarnessError`.
fn question_failure(error: QuestionError) -> ToolOutcome {
    let info = (error.kind == FailureKind::Harness).then(|| ToolErrorInfo {
        name: error.name.clone(),
        code: error.code.clone().unwrap_or_default(),
        reason: None,
    });
    let message = error.message.clone().unwrap_or_else(|| error.name.clone());
    ToolOutcome::failure(message, info)
}

fn args_failure(violation: String) -> ToolOutcome {
    ToolOutcome::failure(
        format!("invalid arguments: {violation}"),
        Some(ToolErrorInfo { name: "ToolArgsError".into(), code: "INVALID_ARGS".into(), reason: None }),
    )
}

/// One registered `ask_user_question` definition.
pub struct AskUserTool {
    mode: Mode,
    parameters: Value,
    output: Value,
    service: Arc<UserQuestionService>,
}

impl AskUserTool {
    pub fn new(mode: Mode, service: Arc<UserQuestionService>) -> Self {
        let (parameters, output) = match &mode {
            Mode::Legacy => (legacy_parameters(), legacy_output()),
            Mode::Timed(timeout) => (timed_parameters(*timeout), timed_output()),
        };
        Self { mode, parameters, output, service }
    }

    pub fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: TOOL.into(),
            description: match self.mode {
                Mode::Legacy => legacy_description(),
                Mode::Timed(_) => timed_description(),
            },
            parameters: self.parameters.clone(),
            defer_loading: false,
        }
    }

    async fn value(&self, args: &Value, call: &ToolInvocation) -> Result<Value, ToolOutcome> {
        let questions = args["questions"].as_array().cloned().unwrap_or_default();
        let request = AskUserQuestionRequest {
            questions: question_items(&questions),
            agent: Some(call.agent.clone()),
            signal: Some(call.signal.clone()),
            wait: None,
        };
        let Mode::Timed(default_timeout) = self.mode else {
            let answer = self.service.ask(request).await.map_err(question_failure)?;
            return Ok(answer_value(&answer));
        };
        let timeout = validate_timeout(args.get("timeout").unwrap_or(&json!(default_timeout))).map_err(args_failure)?;
        validate_question_ids(&questions).map_err(args_failure)?;
        if timeout != -1 {
            let result = self
                .service
                .ask_timed(request, &call.call_id, (timeout * 1000) as f64)
                .await
                .map_err(question_failure)?;
            return Ok(match result {
                TimedUserQuestionResult::Answered(answer) => answer_value(&answer),
                TimedUserQuestionResult::Pending { call_id } => {
                    json!({ "pending": true, "callId": call_id, "message": PENDING_NOTICE })
                }
            });
        }
        // `wait` without `timed`: the indefinite form still keys the Client
        // card by call id; the legacy tool keeps its unkeyed request.
        let request = AskUserQuestionRequest {
            wait: Some(QuestionWait { call_id: call.call_id.clone(), timed: None }),
            ..request
        };
        let answer = self.service.ask(request).await.map_err(question_failure)?;
        Ok(answer_value(&answer))
    }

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
        let value = match self.value(&args, &call).await {
            Ok(value) => value,
            Err(outcome) => return outcome,
        };
        let violations = validate(&self.output, &value, "");
        if !violations.is_empty() {
            return ToolOutcome::failure(
                format!("tool \"{TOOL}\" returned invalid output: {}", violations.join("; ")),
                Some(ToolErrorInfo { name: "ToolOutputError".into(), code: "INVALID_TOOL_OUTPUT".into(), reason: None }),
            );
        }
        // `render`: the value as compact JSON text.
        ToolOutcome::success(vec![json!({ "type": "text", "text": value.to_string() })], value)
    }
}

struct Handler(Arc<AskUserTool>);

impl ToolHandler for Handler {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        Box::pin(self.0.clone().run(call))
    }

    fn output_schema(&self) -> Option<Value> {
        Some(self.0.output.clone())
    }
}

/// `@deepseek-ai/dsh-tool-ask-user`.
pub struct ToolAskUserPlugin;

impl Plugin for ToolAskUserPlugin {
    fn name(&self) -> &str {
        NAME
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "userQuestions"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let mode = resolve_config(&config)?;
        let service = ctx.get::<UserQuestionService>("userQuestions").ok_or("the userQuestions service is unavailable")?;
        let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
        let tool = Arc::new(AskUserTool::new(mode, service));
        tools.register(ctx, tool.definition(), Some(Arc::new(Handler(tool.clone()))))?;
        Ok(())
    }
}
