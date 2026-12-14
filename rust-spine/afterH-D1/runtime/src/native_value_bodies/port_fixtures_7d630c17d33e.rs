#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_sessionSnapshot(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("sessionId", borrowed(value)), ("pendingSubmissions", Projection::Array(vec![])), ("running", Projection::Bool(false)), ("subagent", Projection::Null), ("removed", Projection::Bool(false)), ("openState", Projection::Text(&[111, 112, 101, 110])), ("openError", Projection::Null), ("hasMore", Projection::Bool(false)), ("loadingOlder", Projection::Bool(false)), ("historyLoadStatus", Projection::Text(&[105, 100, 108, 101])), ("historyWasPartial", Projection::Bool(false)), ("promptError", Projection::Null), ("blank", Projection::Bool(false)), ("lastAgentError", Projection::Null), ("promptAttempted", Projection::Bool(false)), ("awaitingFirstTurn", Projection::Bool(false))]))
}
