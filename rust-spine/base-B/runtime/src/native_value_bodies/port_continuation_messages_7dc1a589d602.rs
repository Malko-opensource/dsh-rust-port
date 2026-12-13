#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_agentMessageSource(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("kind", Projection::Text(&[97, 103, 101, 110, 116, 45, 109, 101, 115, 115, 97, 103, 101])), ("form", Projection::Text(&[114, 101, 108, 97, 121])), ("senderSessionId", borrowed(required_field(value, "id", &[105, 100])?))]))
}
