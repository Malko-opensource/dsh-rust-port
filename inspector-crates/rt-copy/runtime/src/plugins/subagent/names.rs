//! Model-facing agent names (packages/subagent/subagent/src/names.ts). Each
//! child's name is unique among its creator's children and is recorded in
//! the creator's catalog; a member's full name is the slash-separated path
//! of names from the root, whose own name is `lead`.
use super::error::{SubagentError, SubagentErrorCode};
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, Mutex};

/// The root agent's fixed name; no child may take it.
pub const ROOT_AGENT_NAME: &str = "lead";

/// `/^[a-z][a-z0-9-]{0,31}$/u` other than `lead`.
pub fn is_agent_name(value: &str) -> bool {
    let mut chars = value.chars();
    let Some(first) = chars.next() else { return false };
    first.is_ascii_lowercase()
        && value.chars().count() <= 32
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && value != ROOT_AGENT_NAME
}

/// Append a child's name to its creator's path; the root's path is `""`.
pub fn join_agent_path(parent_path: Option<&str>, name: Option<&str>) -> Option<String> {
    match (parent_path, name) {
        (Some(""), Some(name)) => Some(name.to_owned()),
        (Some(parent), Some(name)) => Some(format!("{parent}/{name}")),
        _ => None,
    }
}

/// `lead` for the root, the full path, or the Session id.
pub fn agent_address(path: Option<&str>, id: &str) -> String {
    match path {
        Some("") => ROOT_AGENT_NAME.to_owned(),
        Some(path) => path.to_owned(),
        None => id.to_owned(),
    }
}

/// The creator's path of a non-empty descendant path.
pub fn parent_agent_path(path: &str) -> String {
    match path.rfind('/') {
        Some(separator) => path[..separator].to_owned(),
        None => String::new(),
    }
}

/// A sibling name held from admission until the creator's catalog commits
/// or startup fails. Dropping it does not release; call [`Self::release`].
pub struct SiblingNameReservation {
    pub name: String,
    release: Box<dyn Fn() + Send + Sync>,
}

impl SiblingNameReservation {
    /// Return the name to the pool; repeated calls are harmless.
    pub fn release(&self) {
        (self.release)()
    }
}

/// Names claimed by in-flight creations, keyed by the exact live creator
/// (`SiblingNameReservations`). The key is the creator's identity token.
#[derive(Default)]
pub struct SiblingNameReservations {
    pending: Arc<Mutex<HashMap<usize, BTreeSet<String>>>>,
}

impl SiblingNameReservations {
    /// Claim a name before startup awaits, so concurrent siblings cannot
    /// share it. Omission selects the first free `agent-N`.
    pub fn reserve(
        &self,
        parent: usize,
        committed: &BTreeSet<String>,
        requested: Option<&str>,
    ) -> Result<SiblingNameReservation, SubagentError> {
        let mut pending = self.pending.lock().unwrap();
        let held = pending.entry(parent).or_default();
        let taken = |name: &str| committed.contains(name) || held.contains(name);
        let name = match requested {
            None => {
                let mut ordinal = 1u64;
                while taken(&format!("agent-{ordinal}")) {
                    ordinal += 1;
                }
                format!("agent-{ordinal}")
            }
            Some(requested) => {
                if !is_agent_name(requested) {
                    if held.is_empty() {
                        pending.remove(&parent);
                    }
                    return Err(SubagentError::new(
                        format!(
                            "agent name {} is invalid; use 1-32 lower-case letters, digits, or hyphens starting with a letter, other than \"{ROOT_AGENT_NAME}\"",
                            json_string(requested)
                        ),
                        SubagentErrorCode::InvalidAgentName,
                    ));
                }
                if taken(requested) {
                    if held.is_empty() {
                        pending.remove(&parent);
                    }
                    return Err(SubagentError::new(
                        format!(
                            "agent name {} is already used by another subagent you created; choose another name",
                            json_string(requested)
                        ),
                        SubagentErrorCode::DuplicateAgentName,
                    ));
                }
                requested.to_owned()
            }
        };
        held.insert(name.clone());
        let pool = self.pending.clone();
        let released = name.clone();
        Ok(SiblingNameReservation {
            name,
            release: Box::new(move || {
                let mut pending = pool.lock().unwrap();
                if let Some(held) = pending.get_mut(&parent) {
                    held.remove(&released);
                    if held.is_empty() {
                        pending.remove(&parent);
                    }
                }
            }),
        })
    }
}

/// `JSON.stringify(text)`.
pub fn json_string(text: &str) -> String {
    serde_json::to_string(text).expect("string serializes")
}
