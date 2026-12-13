#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_resolveOptions(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("providerId", borrowed(required_field(value, "providerId", &[112, 114, 111, 118, 105, 100, 101, 114, 73, 100])?)), ("idleTimeoutMs", borrowed(required_field(value, "idleTimeoutMs", &[105, 100, 108, 101, 84, 105, 109, 101, 111, 117, 116, 77, 115])?))]))
}
