#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isSessionIdList(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 32) && ((value.and_then(JsonRef::items).expect("array guard").len() as f64) > (0f64))) && every(value, |item_0| Ok((kind_in(Some(item_0), 16) && !((text_is(Some(item_0), &[]))))))?))
}
