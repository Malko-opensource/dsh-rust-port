#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_codeOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if ((kind_in(value, 98) && !(kind_in(value, 2))) && field(value, "code", &[99, 111, 100, 101]).is_some()) { borrowed(field(value, "code", &[99, 111, 100, 101])) } else { Projection::Undefined })
}
