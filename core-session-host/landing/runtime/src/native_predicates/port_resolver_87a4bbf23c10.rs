#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isUnselectedPackageMiss(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    let slot_0 = value;
    Ok(((text_is(required_field(slot_0, "code", &[99, 111, 100, 101])?, &[77, 79, 68, 85, 76, 69, 95, 78, 79, 84, 95, 70, 79, 85, 78, 68])) && kind_in(required_field(slot_0, "path", &[112, 97, 116, 104])?, 1)))
}
