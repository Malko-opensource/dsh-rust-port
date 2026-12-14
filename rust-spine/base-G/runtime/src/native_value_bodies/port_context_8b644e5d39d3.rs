#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_piTool(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("name", borrowed(required_field(value, "name", &[110, 97, 109, 101])?)), ("description", borrowed(required_field(value, "description", &[100, 101, 115, 99, 114, 105, 112, 116, 105, 111, 110])?)), ("parameters", borrowed(required_field(value, "parameters", &[112, 97, 114, 97, 109, 101, 116, 101, 114, 115])?))]))
}
