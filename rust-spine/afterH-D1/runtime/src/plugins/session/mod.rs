//! The session area: `dsh-working-directory`, `dsh-session-title`,
//! `dsh-session-log-deepseek`, `dsh-command-feedback` and
//! `dsh-message-feedback`. These replace `plugins/interim/session.rs` and
//! `plugins/interim/feedback.rs`.
//!
//! `dsh-session-title-llm` and `dsh-session-title-first-prompt-llm` are not
//! ported: the SDK application disables the base bundle's `session-title-llm`
//! row (packages/bundle/sdk-app/cordis.patch.yml), so no SDK profile composes
//! a title provider. [`session_title::SessionTitleService::register`] is the
//! seam a provider registers through.
pub mod feedback;
pub mod session_log_deepseek;
pub mod session_title;
pub mod working_directory;

pub use working_directory::{WorkingDirectoryErrorCode, WorkingDirectoryFailure, WorkingDirectoryService};

use crate::plugin_host::fiber::Plugin;
use serde_json::{json, Value};
use std::sync::Arc;

/// `createUserMessage({ content, source })`: a new user message with a fresh id.
pub(crate) fn user_message(content: Value, source: Value) -> Value {
    json!({
        "content": content,
        "source": source,
        "role": "user",
        "id": crate::plugins::new_id(),
    })
}

/// The live events of an agent's Session, parsed, without the header line.
pub(crate) fn events_of(agent: &crate::plugins::agent_loop::Agent) -> Vec<Value> {
    agent
        .session()
        .logical_events()
        .unwrap_or_default()
        .iter()
        .filter_map(|text| serde_json::from_str::<Value>(text).ok())
        .filter(|event| event["type"] != "session")
        .collect()
}

pub(crate) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    match name {
        working_directory::PACKAGE => Some(working_directory::plugin()),
        session_title::PACKAGE => Some(session_title::plugin()),
        session_log_deepseek::PACKAGE => Some(session_log_deepseek::plugin()),
        feedback::COMMAND_PACKAGE => Some(feedback::command_plugin()),
        feedback::MESSAGE_PACKAGE => Some(feedback::message_plugin()),
        _ => None,
    }
}
