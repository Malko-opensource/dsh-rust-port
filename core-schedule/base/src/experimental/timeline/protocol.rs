//! Port of `src/protocol.ts`: the owner client's `/timeline` RPC requests.

use serde_json::Value;

use crate::experimental::liveshare_protocol::js_json::JsJson;

use super::checkpoint::CHECKPOINT_BYTES;
use super::policy::OUTPUT_LANGUAGES;
use super::records::{
    parse_annotation_id, parse_annotation_target, parse_annotation_text, parse_control_target,
    parse_id, parse_priority, Target,
};
use super::zod::{error_message, Check};

/// Authenticated RPC channel for Timeline edits.
pub const TIMELINE_CHANNEL: &str = "/timeline";
/// Method for applying a user edit.
pub const TIMELINE_EDIT: &str = "edit";
/// Method for reporting the owner browser's resolved UI language.
pub const TIMELINE_LOCALE: &str = "locale";

/// A validated user action (`editRequestSchema`).
#[derive(Clone, Debug, PartialEq)]
pub enum UserEdit {
    Import {
        session_id: String,
        id: String,
        content: String,
        copy: bool,
        continue_: bool,
    },
    Remove {
        session_id: String,
        tree: String,
        draft: Option<bool>,
    },
    Control {
        session_id: String,
        target: Target,
        id: String,
        intent: String,
        text: String,
    },
    Delivery {
        session_id: String,
        id: String,
        delivery: String,
    },
    Annotate {
        session_id: String,
        target: Target,
        id: String,
        text: String,
    },
    Priority {
        session_id: String,
        tree: String,
        task: String,
        priority: Option<String>,
    },
}

impl UserEdit {
    pub fn session_id(&self) -> &str {
        match self {
            UserEdit::Import { session_id, .. }
            | UserEdit::Remove { session_id, .. }
            | UserEdit::Control { session_id, .. }
            | UserEdit::Delivery { session_id, .. }
            | UserEdit::Annotate { session_id, .. }
            | UserEdit::Priority { session_id, .. } => session_id,
        }
    }
}

fn session_id(c: &mut Check, value: Option<&Value>) -> Option<String> {
    c.text(value, false, Some(1), Some(256))
}

/// `editRequestSchema.parse(payload)`; `Err` is the `ZodError` message.
/// The request is held JSON ([`JsJson`]), as the edit route parsed it.
pub fn parse_edit_request(payload: &JsJson) -> Result<UserEdit, String> {
    let mut c = Check::new();
    let out = read_edit(&mut c, payload);
    match out {
        Some(edit) if c.ok() => Ok(edit),
        _ => Err(error_message(&c.issues)),
    }
}

fn read_edit(c: &mut Check, payload: &Value) -> Option<UserEdit> {
    let (map, action) = c.discriminator(
        Some(payload),
        "action",
        &[
            "import", "remove", "control", "delivery", "annotate", "priority",
        ],
    )?;
    let before = c.issues.len();
    let get = |key: &str| map.get(key);
    let sid = c.at("sessionId", |c| session_id(c, get("sessionId")));
    let edit = match action.as_str() {
        "import" => {
            let id = c.at("id", |c| c.text(get("id"), false, Some(1), Some(128)));
            let content = c.at("content", |c| {
                let text = c.string(get("content"))?;
                let before = c.issues.len();
                c.length(&text, None, Some(CHECKPOINT_BYTES));
                (c.issues.len() == before).then_some(text)
            });
            let flag = |c: &mut Check, key: &str| match get(key) {
                None => Some(false),
                some => c.at(key, |c| c.boolean(some)),
            };
            let copy = flag(c, "copy");
            let continue_ = flag(c, "continue");
            c.strict(
                map,
                &["action", "sessionId", "id", "content", "copy", "continue"],
            );
            Some(UserEdit::Import {
                session_id: sid.clone()?,
                id: id?,
                content: content?,
                copy: copy?,
                continue_: continue_?,
            })
        }
        "remove" => {
            let tree = c.at("tree", |c| parse_id(c, get("tree")));
            let draft = match get("draft") {
                None => Some(None),
                some => c.at("draft", |c| c.boolean(some)).map(Some),
            };
            c.strict(map, &["action", "sessionId", "tree", "draft"]);
            Some(UserEdit::Remove {
                session_id: sid.clone()?,
                tree: tree?,
                draft: draft?,
            })
        }
        "control" => {
            let target = c.at("target", |c| parse_control_target(c, get("target")));
            let id = c.at("id", |c| parse_annotation_id(c, get("id")));
            let intent = c.at("intent", |c| c.one_of(get("intent"), &["pause", "resume"]));
            let text = c.at("text", |c| parse_annotation_text(c, get("text")));
            c.strict(
                map,
                &["action", "sessionId", "target", "id", "intent", "text"],
            );
            Some(UserEdit::Control {
                session_id: sid.clone()?,
                target: target?,
                id: id?,
                intent: intent?,
                text: text?,
            })
        }
        "delivery" => {
            let id = c.at("id", |c| parse_annotation_id(c, get("id")));
            let delivery = c.at("delivery", |c| {
                c.one_of(get("delivery"), &["accepted", "unknown"])
            });
            c.strict(map, &["action", "sessionId", "id", "delivery"]);
            Some(UserEdit::Delivery {
                session_id: sid.clone()?,
                id: id?,
                delivery: delivery?,
            })
        }
        "annotate" => {
            let target = c.at("target", |c| parse_annotation_target(c, get("target")));
            let id = c.at("id", |c| parse_annotation_id(c, get("id")));
            let text = c.at("text", |c| parse_annotation_text(c, get("text")));
            c.strict(map, &["action", "sessionId", "target", "id", "text"]);
            Some(UserEdit::Annotate {
                session_id: sid.clone()?,
                target: target?,
                id: id?,
                text: text?,
            })
        }
        _ => {
            let tree = c.at("tree", |c| parse_id(c, get("tree")));
            let task = c.at("task", |c| parse_id(c, get("task")));
            let priority = c.at("priority", |c| parse_priority(c, get("priority")));
            c.strict(map, &["action", "sessionId", "tree", "task", "priority"]);
            Some(UserEdit::Priority {
                session_id: sid.clone()?,
                tree: tree?,
                task: task?,
                priority: priority?,
            })
        }
    };
    (c.issues.len() == before).then_some(edit).flatten()
}

/// `browserLanguageSchema.parse(payload)`.
pub fn parse_browser_language(payload: &Value) -> Result<String, String> {
    let mut c = Check::new();
    match c.one_of(Some(payload), &OUTPUT_LANGUAGES) {
        Some(language) => Ok(language),
        None => Err(error_message(&c.issues)),
    }
}
