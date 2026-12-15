#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_configOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if ((kind_in(required_field(value, "config", &[99, 111, 110, 102, 105, 103])?, 98) && !(kind_in(required_field(value, "config", &[99, 111, 110, 102, 105, 103])?, 2))) && !(kind_in(required_field(value, "config", &[99, 111, 110, 102, 105, 103])?, 32))) { borrowed(required_field(value, "config", &[99, 111, 110, 102, 105, 103])?) } else { Projection::Object(vec![]) })
}
