//! Local seam for the `tools/post-execute` contract (spine asks 20 and 21).
//!
//! The port's tools registry has no post-execute waterfall yet. These are the
//! proposed shapes (packages/core/tools/src/contracts.ts `ToolExecution`,
//! `PostToolDecision`); the spill policy is written against them as a pure
//! transformation and is wired once the registry dispatches the event. Not
//! registered as an [`crate::plugin_host::Event`] here: the spine owns the
//! event names.
use crate::plugin_host::registries::{AgentRef, Signal};
use serde_json::Value;

/// One tool execution as listeners see it.
pub struct ToolExecution {
    /// The agent on whose behalf the call runs, when there is one.
    pub agent: Option<AgentRef>,
    /// `exec.parent`: the enclosing execution of a nested call.
    pub parent: Option<String>,
    pub name: String,
    pub call_id: String,
    pub arguments: Value,
    pub signal: Signal,
}

/// `PostToolDecision`.
#[derive(Clone, Debug, PartialEq)]
pub enum PostToolDecision {
    /// Keep the call successful; `content` replaces the result content,
    /// `value` replaces the program value (the two are exclusive).
    Accept {
        content: Option<Vec<Value>>,
        value: Option<Value>,
        additional_contexts: Vec<Value>,
    },
    /// Fail the call with this feedback.
    Block {
        feedback: Vec<Value>,
        info: Option<Value>,
        additional_contexts: Vec<Value>,
    },
}

impl PostToolDecision {
    /// `{ kind: 'accept' }`, the default at the end of the chain.
    pub fn accept() -> Self {
        Self::Accept {
            content: None,
            value: None,
            additional_contexts: Vec::new(),
        }
    }
}
