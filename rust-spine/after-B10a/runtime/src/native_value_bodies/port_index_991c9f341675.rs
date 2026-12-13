#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_isAborted(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(borrowed(required_field(value, "aborted", &[97, 98, 111, 114, 116, 101, 100])?))
}

pub fn f_stepIdentity(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("turn", borrowed(required_field(value, "turn", &[116, 117, 114, 110])?)), ("step", borrowed(required_field(value, "step", &[115, 116, 101, 112])?))]))
}
