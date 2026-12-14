#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_h2Options(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if kind_in(required_field(value, "allowH2", &[97, 108, 108, 111, 119, 72, 50])?, 1) { Projection::Object(vec![]) } else { Projection::Object(vec![("allowH2", borrowed(required_field(value, "allowH2", &[97, 108, 108, 111, 119, 72, 50])?))]) })
}
