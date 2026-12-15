#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isWindowsStartCancellationError(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((((text_is(required_field(value, "name", &[110, 97, 109, 101])?, &[69, 114, 114, 111, 114])) && (text_is(required_field(value, "message", &[109, 101, 115, 115, 97, 103, 101])?, &[115, 117, 98, 112, 114, 111, 99, 101, 115, 115, 32, 116, 97, 114, 103, 101, 116, 32, 115, 116, 97, 114, 116, 32, 119, 97, 115, 32, 99, 97, 110, 99, 101, 108, 108, 101, 100]))) && kind_in(required_field(value, "code", &[99, 111, 100, 101])?, 1)) && kind_in(required_field(value, "syscall", &[115, 121, 115, 99, 97, 108, 108])?, 1)) && kind_in(required_field(value, "path", &[112, 97, 116, 104])?, 1)))
}
