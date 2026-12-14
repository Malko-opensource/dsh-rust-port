#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_drivableMode(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(borrowed(required_field(value, "sessionMode", &[115, 101, 115, 115, 105, 111, 110, 77, 111, 100, 101])?))
}
