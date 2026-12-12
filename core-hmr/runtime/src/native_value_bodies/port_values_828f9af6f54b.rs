#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_record(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (kind_in(value, 98) && !(kind_in(value, 2))) { borrowed(value) } else { Projection::Object(vec![]) })
}
