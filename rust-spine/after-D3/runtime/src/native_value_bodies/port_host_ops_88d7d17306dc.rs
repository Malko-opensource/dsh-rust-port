#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_kindOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (text_is(value, &[102, 105, 108, 101])) { Projection::Text(&[102, 105, 108, 101]) } else { if (text_is(value, &[100, 105, 114, 101, 99, 116, 111, 114, 121])) { Projection::Text(&[100, 105, 114]) } else { Projection::Text(&[111, 116, 104, 101, 114]) } })
}

pub fn f_sizeOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok({ let left = field(value, "size", &[115, 105, 122, 101]); if kind_in(left, 3) { Projection::Number(0f64) } else { borrowed(left) } })
}
