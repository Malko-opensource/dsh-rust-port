#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_hasProvidedCwd(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(kind_in(required_field(value, "cwd", &[99, 119, 100])?, 1)))
}
