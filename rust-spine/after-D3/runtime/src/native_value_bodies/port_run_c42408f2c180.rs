#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_acpContentText(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (text_is(required_field(value, "type", &[116, 121, 112, 101])?, &[116, 101, 120, 116])) { borrowed(required_field(value, "text", &[116, 101, 120, 116])?) } else { Projection::Text(&[]) })
}
