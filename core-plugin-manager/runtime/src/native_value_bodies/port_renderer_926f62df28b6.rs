#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_nodeSignatures(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if ((text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[102, 117, 110, 99, 116, 105, 111, 110])) || (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[99, 111, 110, 115, 116, 114, 117, 99, 116, 111, 114]))) { Projection::Array(vec![borrowed(required_field(value, "signature", &[115, 105, 103, 110, 97, 116, 117, 114, 101])?)]) } else { Projection::Array(vec![]) })
}
