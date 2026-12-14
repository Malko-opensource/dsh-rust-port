#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_outsideWorkspaceDenial(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("reason", borrowed(value)), ("info", Projection::Object(vec![("name", Projection::Text(&[70, 115, 69, 114, 114, 111, 114])), ("code", Projection::Text(&[70, 83, 95, 83, 65, 78, 68, 66, 79, 88, 95, 68, 69, 78, 73, 69, 68]))]))]))
}
