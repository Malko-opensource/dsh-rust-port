//! Fold of `ask_user_question` tool events into the answerable question
//! set, and its Session projection
//! (packages/interaction/user-questions/src/projection.ts).
//!
//! Where the original returns the same fold object for an event that
//! changes nothing, [`apply_user_question_event`] returns `None`.
use super::types::*;
use crate::plugin_host::registries::projections::ProjectionDefinition;
use serde_json::{Map, Value};
use std::sync::Arc;

/// Tool whose calls this projection tracks.
pub const ASK_USER_QUESTION_TOOL: &str = "ask_user_question";
/// The parameter only the timed schema declares.
pub const TIMED_WAIT_PARAMETER: &str = "timeout";
/// `TOOL_OUTCOME_UNKNOWN` (packages/session).
pub const TOOL_OUTCOME_UNKNOWN: &str = "TOOL_OUTCOME_UNKNOWN";

/// The pure fold state. `questions` is shared, so an unchanged view stays
/// the same allocation (the original's referentially stable wire value).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserQuestionFold {
    pub timed: bool,
    pub questions: Arc<UserQuestionProjectionView>,
}

/// Host projection state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UserQuestionProjectionState {
    pub inherited_event_count: u64,
    pub fold: UserQuestionFold,
}

/// Whether one logged tool schema is the timed `ask_user_question` tool's.
pub fn is_timed_ask_user_question_schema(name: &str, parameters: &Value) -> bool {
    name == ASK_USER_QUESTION_TOOL
        && parameters
            .get("properties")
            .and_then(Value::as_object)
            .is_some_and(|properties| properties.contains_key(TIMED_WAIT_PARAMETER))
}

/// An optional field of a loose zod object: absent is fine, anything but
/// the expected type fails the whole parse.
fn optional<'a, T>(object: &'a Map<String, Value>, key: &str, read: impl Fn(&'a Value) -> Option<T>) -> Result<Option<T>, ()> {
    match object.get(key) {
        None => Ok(None),
        Some(value) => read(value).map(Some).ok_or(()),
    }
}

fn tool_question(value: &Value) -> Result<AskUserQuestionItem, ()> {
    let object = value.as_object().ok_or(())?;
    let id = object.get("id").and_then(Value::as_str).ok_or(())?;
    let question = object.get("question").and_then(Value::as_str).ok_or(())?;
    let header = optional(object, "header", |value| value.as_str().map(str::to_owned))?;
    let options = optional(object, "options", |value| {
        value
            .as_array()?
            .iter()
            .map(|option| {
                let option = option.as_object()?;
                let label = option.get("label")?.as_str()?.to_owned();
                let description = match option.get("description") {
                    None => None,
                    Some(value) => Some(value.as_str()?.to_owned()),
                };
                Some(AskUserQuestionOption { label, description })
            })
            .collect::<Option<Vec<_>>>()
    })?;
    let multi_select = optional(object, "multi_select", Value::as_bool)?;
    Ok(AskUserQuestionItem {
        header,
        options,
        multi_select,
        ..AskUserQuestionItem::new(id, question)
    })
}

/// The question batch of logged `ask_user_question` arguments, in service
/// vocabulary; `None` when the arguments are unreadable (`questionsOf`).
pub fn questions_of(arguments_text: &str) -> Option<Vec<AskUserQuestionItem>> {
    let parsed: Value = serde_json::from_str(arguments_text).ok()?;
    let questions = parsed.as_object()?.get("questions")?.as_array()?;
    if questions.is_empty() {
        return None;
    }
    questions.iter().map(tool_question).collect::<Result<_, _>>().ok()
}

/// The first text block's text.
fn first_text(content: &Value) -> Option<&str> {
    content
        .as_array()?
        .iter()
        .find(|block| block["type"] == "text")
        .map(|block| block["text"].as_str().unwrap_or_default())
}

fn is_pending_result(content: &Value) -> bool {
    first_text(content)
        .and_then(|text| serde_json::from_str::<Value>(text).ok())
        .is_some_and(|parsed| parsed.is_object() && parsed["pending"] == Value::Bool(true))
}

/// A strict zod object: only `keys` may appear.
fn strict<'a>(value: &'a Value, keys: &[&str]) -> Option<&'a Map<String, Value>> {
    let object = value.as_object()?;
    object.keys().all(|key| keys.contains(&key.as_str())).then_some(object)
}

/// An optional string of a strict object (absent, never `null`).
fn optional_string(object: &Map<String, Value>, key: &str) -> Option<Option<String>> {
    match object.get(key) {
        None => Some(None),
        Some(value) => Some(Some(value.as_str()?.to_owned())),
    }
}

fn strings_of(value: &Value) -> Option<Vec<String>> {
    value.as_array()?.iter().map(|item| item.as_str().map(str::to_owned)).collect()
}

/// `answerSchema` (strict).
pub fn answer_item(value: &Value) -> Option<AskUserQuestionAnswerItem> {
    let object = strict(value, &["id", "selected", "custom"])?;
    Some(AskUserQuestionAnswerItem {
        id: object.get("id")?.as_str()?.to_owned(),
        selected: strings_of(object.get("selected")?)?,
        custom: optional_string(object, "custom")?,
    })
}

/// `optionSchema` (strict).
fn option_item(value: &Value) -> Option<AskUserQuestionOption> {
    let object = strict(value, &["label", "description"])?;
    Some(AskUserQuestionOption {
        label: object.get("label")?.as_str()?.to_owned(),
        description: optional_string(object, "description")?,
    })
}

/// `questionSchema` (strict, service vocabulary, no intent).
fn question_item(value: &Value) -> Option<AskUserQuestionItem> {
    let object = strict(value, &["id", "question", "detail", "header", "options", "multiSelect"])?;
    let options = match object.get("options") {
        None => None,
        Some(value) => Some(value.as_array()?.iter().map(option_item).collect::<Option<Vec<_>>>()?),
    };
    let multi_select = match object.get("multiSelect") {
        None => None,
        Some(value) => Some(value.as_bool()?),
    };
    Some(AskUserQuestionItem {
        detail: optional_string(object, "detail")?,
        header: optional_string(object, "header")?,
        options,
        multi_select,
        ..AskUserQuestionItem::new(object.get("id")?.as_str()?, object.get("question")?.as_str()?)
    })
}

/// The answer batch of one recorded text (`answerBatchOf`).
fn answer_batch_of(content: &Value) -> Option<Vec<AskUserQuestionAnswerItem>> {
    let parsed: Value = serde_json::from_str(first_text(content)?).ok()?;
    parsed.as_object()?.get("answers")?.as_array()?.iter().map(answer_item).collect()
}

/// Close one answerable question and keep its answers; `None` when that
/// call was not answerable.
fn settle_question(
    view: &UserQuestionProjectionView,
    call_id: &str,
    answers: Vec<AskUserQuestionAnswerItem>,
) -> Option<UserQuestionProjectionView> {
    let question = view.active.iter().find(|item| item.call_id == call_id)?;
    let mut settled = view.settled.clone();
    settled.push(SettledUserQuestion { call_id: question.call_id.clone(), answers });
    Some(UserQuestionProjectionView {
        active: view.active.iter().filter(|item| item.call_id != call_id).cloned().collect(),
        settled,
    })
}

fn with_view(fold: &UserQuestionFold, view: UserQuestionProjectionView) -> UserQuestionFold {
    UserQuestionFold { timed: fold.timed, questions: Arc::new(view) }
}

fn open(view: &UserQuestionProjectionView, call_id: &str, questions: Vec<AskUserQuestionItem>, state: UserQuestionState) -> UserQuestionProjectionView {
    let mut active: Vec<PendingUserQuestion> = view.active.iter().filter(|item| item.call_id != call_id).cloned().collect();
    active.push(PendingUserQuestion { call_id: call_id.to_owned(), questions, state });
    UserQuestionProjectionView { active, settled: view.settled.clone() }
}

/// Apply one Session event (`applyUserQuestionEvent`); `None` when it
/// changes nothing.
pub fn apply_user_question_event(fold: &UserQuestionFold, event: &Value) -> Option<UserQuestionFold> {
    let view = &*fold.questions;
    let data = &event["data"];
    match event["type"].as_str()? {
        "request/header" => {
            let timed = data["header"]["tools"].as_array().is_some_and(|tools| {
                tools.iter().any(|tool| {
                    tool.is_object()
                        && tool["parameters"].is_object()
                        && tool["name"].as_str().is_some_and(|name| is_timed_ask_user_question_schema(name, &tool["parameters"]))
                })
            });
            (timed != fold.timed).then(|| UserQuestionFold { timed, questions: fold.questions.clone() })
        }
        "tool/call" => {
            if !fold.timed || data["name"] != ASK_USER_QUESTION_TOOL {
                return None;
            }
            let questions = questions_of(data["arguments"].as_str()?)?;
            let call_id = data["callId"].as_str()?;
            Some(with_view(fold, open(view, call_id, questions, UserQuestionState::Open)))
        }
        "tool/result" => {
            let message = &data["message"];
            let call_id = message["toolCallId"].as_str()?;
            if !view.active.iter().any(|question| question.call_id == call_id) {
                return None;
            }
            if is_pending_result(&message["content"]) || data["error"]["code"] == TOOL_OUTCOME_UNKNOWN {
                let mut next = view.clone();
                for question in &mut next.active {
                    if question.call_id == call_id {
                        question.state = UserQuestionState::Continued;
                    }
                }
                return Some(with_view(fold, next));
            }
            let answers = (data.get("error").is_none() && message["isError"] != Value::Bool(true))
                .then(|| answer_batch_of(&message["content"]))
                .flatten();
            Some(with_view(
                fold,
                match answers {
                    None => UserQuestionProjectionView {
                        active: view.active.iter().filter(|question| question.call_id != call_id).cloned().collect(),
                        settled: view.settled.clone(),
                    },
                    Some(answers) => settle_question(view, call_id, answers)?,
                },
            ))
        }
        "tool/ptc-dispatch" => {
            if data["name"] != ASK_USER_QUESTION_TOOL || data["isError"] == Value::Bool(true) || !is_pending_result(&data["content"]) {
                return None;
            }
            let questions = questions_of(&serde_json::to_string(&data["arguments"]).ok()?)?;
            let call_id = data["subCallId"].as_str()?;
            Some(with_view(fold, open(view, call_id, questions, UserQuestionState::Continued)))
        }
        "user/message" => {
            let source = &data["source"];
            if source["kind"] != "user-question-reply" {
                return None;
            }
            let answers = answer_batch_of(&data["content"]).unwrap_or_default();
            settle_question(view, source["callId"].as_str()?, answers).map(|next| with_view(fold, next))
        }
        _ => None,
    }
}

/// Fold a whole Session log (`foldUserQuestions`).
pub fn fold_user_questions<'a>(events: impl IntoIterator<Item = &'a Value>) -> UserQuestionProjectionView {
    let mut fold = UserQuestionFold::default();
    for event in events {
        if let Some(next) = apply_user_question_event(&fold, event) {
            fold = next;
        }
    }
    (*fold.questions).clone()
}

/// The `userQuestions` projection unit.
pub struct UserQuestionProjection;

impl ProjectionDefinition for UserQuestionProjection {
    type State = UserQuestionProjectionState;
    fn key(&self) -> &'static str {
        "userQuestions"
    }
    fn state_version(&self) -> u32 {
        2
    }
    fn init(&self, _header: &Value, inherited_event_count: u64) -> UserQuestionProjectionState {
        UserQuestionProjectionState { inherited_event_count, fold: UserQuestionFold::default() }
    }
    fn apply(&self, state: &mut UserQuestionProjectionState, event: &Value) {
        if event["seq"].as_u64().unwrap_or_default() < state.inherited_event_count {
            return;
        }
        if let Some(next) = apply_user_question_event(&state.fold, event) {
            state.fold = next;
        }
    }
}

/// Restore a checkpointed state (`stateSchema`): service vocabulary only,
/// unique non-empty call ids.
pub fn restore_state(value: &Value) -> Result<UserQuestionProjectionState, String> {
    let object = value.as_object().ok_or("state must be an object")?;
    if object.keys().any(|key| !["inheritedEventCount", "timed", "questions"].contains(&key.as_str())) {
        return Err("unrecognized key in user-question state".into());
    }
    let inherited_event_count = object
        .get("inheritedEventCount")
        .and_then(js_count)
        .filter(|count| *count <= (1u64 << 53) - 1)
        .ok_or("inheritedEventCount must be a non-negative safe integer")?;
    let timed = object.get("timed").and_then(Value::as_bool).ok_or("timed must be a boolean")?;
    let questions = parse_view(object.get("questions").ok_or("questions is required")?)?;
    Ok(UserQuestionProjectionState {
        inherited_event_count,
        fold: UserQuestionFold { timed, questions: Arc::new(questions) },
    })
}

/// The wire view schema (`wire.viewSchema`).
pub fn parse_view(value: &Value) -> Result<UserQuestionProjectionView, String> {
    let invalid = || "invalid user-question view".to_owned();
    let object = strict(value, &["active", "settled"]).ok_or_else(invalid)?;
    let active = object
        .get("active")
        .and_then(Value::as_array)
        .ok_or_else(invalid)?
        .iter()
        .map(|item| {
            let item = strict(item, &["callId", "questions", "state"])?;
            let call_id = item.get("callId")?.as_str().filter(|id| !id.is_empty())?.to_owned();
            let questions = item.get("questions")?.as_array()?.iter().map(question_item).collect::<Option<Vec<_>>>()?;
            if questions.is_empty() {
                return None;
            }
            let state = serde_json::from_value(item.get("state")?.clone()).ok()?;
            Some(PendingUserQuestion { call_id, questions, state })
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(invalid)?;
    let settled = object
        .get("settled")
        .and_then(Value::as_array)
        .ok_or_else(invalid)?
        .iter()
        .map(|item| {
            let item = strict(item, &["callId", "answers"])?;
            Some(SettledUserQuestion {
                call_id: item.get("callId")?.as_str().filter(|id| !id.is_empty())?.to_owned(),
                answers: item.get("answers")?.as_array()?.iter().map(answer_item).collect::<Option<Vec<_>>>()?,
            })
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(invalid)?;
    let ids: std::collections::HashSet<&str> = active.iter().map(|question| question.call_id.as_str()).collect();
    if ids.len() != active.len() {
        return Err("callIds must be unique".into());
    }
    Ok(UserQuestionProjectionView { active, settled })
}

/// A JSON number that is a non-negative integer, whether written as `3` or
/// `3.0` (one JS number; Session writers emit counts as floats).
pub(crate) fn js_count(value: &Value) -> Option<u64> {
    value.as_u64().or_else(|| {
        value
            .as_f64()
            .filter(|number| *number >= 0.0 && number.fract() == 0.0 && *number <= 9_007_199_254_740_991.0)
            .map(|number| number as u64)
    })
}
