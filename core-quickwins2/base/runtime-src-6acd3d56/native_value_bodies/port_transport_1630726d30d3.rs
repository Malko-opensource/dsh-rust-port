#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_objectParams(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if ((truthy(value) && kind_in(value, 98)) && !(kind_in(value, 32))) { borrowed(value) } else { Projection::Object(vec![]) })
}
