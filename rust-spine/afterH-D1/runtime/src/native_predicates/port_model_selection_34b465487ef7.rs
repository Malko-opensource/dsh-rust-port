#![allow(non_snake_case, unused_parens)]
use super::*;

pub fn f_hasText(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((!(kind_in(value, 1)) && !((text_is(value, &[])))))
}

pub fn f_hasConfiguredLlmSelection(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(((!(kind_in(field(value, "provider", &[112, 114, 111, 118, 105, 100, 101, 114]), 1)) || !(kind_in(field(value, "model", &[109, 111, 100, 101, 108]), 1))) || !(kind_in(field(value, "reasoningEffort", &[114, 101, 97, 115, 111, 110, 105, 110, 103, 69, 102, 102, 111, 114, 116]), 1))))
}
