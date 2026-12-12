#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_hasGraphqlFields(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 98) && !(kind_in(value, 2))) && (field(value, "data", &[100, 97, 116, 97]).is_some() || field(value, "errors", &[101, 114, 114, 111, 114, 115]).is_some())))
}
