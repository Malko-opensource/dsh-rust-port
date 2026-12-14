#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isBuildFailure(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((((!(kind_in(value, 2)) && kind_in(value, 98)) && field(value, "errors", &[101, 114, 114, 111, 114, 115]).is_some()) && kind_in(field(value, "errors", &[101, 114, 114, 111, 114, 115]), 32)) && every(field(value, "errors", &[101, 114, 114, 111, 114, 115]), |item_0| Ok((((!(kind_in(Some(item_0), 2)) && kind_in(Some(item_0), 98)) && field(Some(item_0), "text", &[116, 101, 120, 116]).is_some()) && kind_in(field(Some(item_0), "text", &[116, 101, 120, 116]), 16))))?))
}
