#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isRecord(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 98) && !(kind_in(value, 2))) && !(kind_in(value, 32))))
}

pub fn f_isRecurringScheduleRecord(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((((text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[101, 118, 101, 114, 121])) || (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[100, 97, 105, 108, 121]))) || (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[119, 101, 101, 107, 108, 121]))) || (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[99, 114, 111, 110]))) || (text_is(required_field(value, "kind", &[107, 105, 110, 100])?, &[114, 114, 117, 108, 101]))))
}
