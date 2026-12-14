#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_nonEmpty(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (kind_in(value, 1) || (text_is(value, &[]))) { Projection::Undefined } else { borrowed(value) })
}
