#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isRunning(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((kind_in(required_field(value, "exitCode", &[101, 120, 105, 116, 67, 111, 100, 101])?, 2) && kind_in(required_field(value, "signalCode", &[115, 105, 103, 110, 97, 108, 67, 111, 100, 101])?, 2)))
}
