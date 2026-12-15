#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_isShellStartFrame(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((kind_in(value, 98) && !(kind_in(value, 2))) && (text_is(field(value, "t", &[116]), &[115, 104, 101, 108, 108, 45, 115, 116, 97, 114, 116]))))
}
