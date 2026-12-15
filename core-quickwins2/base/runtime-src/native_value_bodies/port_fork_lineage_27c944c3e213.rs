#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_forkLineageValue(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("origin", Projection::Text(&[102, 111, 114, 107])), ("sourceSessionId", borrowed(value)), ("authoredByViewer", Projection::Bool(true)), ("workspaceReadOnly", Projection::Bool(true))]))
}
