#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_presentCall(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("card", Projection::Text(&[103, 101, 110, 101, 114, 105, 99])), ("title", Projection::Text(&[114, 97, 108, 112, 104])), ("rawInput", borrowed(required_field(value, "objective", &[111, 98, 106, 101, 99, 116, 105, 118, 101])?))]))
}
