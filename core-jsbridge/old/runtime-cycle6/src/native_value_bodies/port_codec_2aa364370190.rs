#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_obj(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if ((kind_in(value, 98) && !(kind_in(value, 2))) && !(kind_in(value, 32))) { borrowed(value) } else { Projection::Undefined })
}

pub fn f_topLevelDecisionOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if ((text_is(value, &[97, 112, 112, 114, 111, 118, 101])) || (text_is(value, &[98, 108, 111, 99, 107]))) { borrowed(value) } else { Projection::Undefined })
}

pub fn f_permissionDecisionOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (((text_is(value, &[97, 108, 108, 111, 119])) || (text_is(value, &[100, 101, 110, 121]))) || (text_is(value, &[97, 115, 107]))) { borrowed(value) } else { Projection::Undefined })
}
