#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_incompatiblePlugin(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("name", borrowed(required_field(value, "name", &[110, 97, 109, 101])?)), ("version", borrowed(required_field(value, "version", &[118, 101, 114, 115, 105, 111, 110])?)), ("runtimeVersion", borrowed(required_field(value, "runtimeVersion", &[114, 117, 110, 116, 105, 109, 101, 86, 101, 114, 115, 105, 111, 110])?)), ("requirements", borrowed(required_field(value, "requirements", &[114, 101, 113, 117, 105, 114, 101, 109, 101, 110, 116, 115])?))]))
}
