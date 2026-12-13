#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_executableIcon<'a>(args: &[Option<JsonRef<'a>>]) -> Result<Projection<'a>, PredicateError> {
    Ok(if (text_is(required_field(args.get(1).copied().flatten(), "platform", &[112, 108, 97, 116, 102, 111, 114, 109])?, &[119, 105, 110, 51, 50])) { Projection::Object(vec![("kind", Projection::Text(&[101, 120, 101, 99, 117, 116, 97, 98, 108, 101])), ("path", borrowed(args.get(0).copied().flatten()))]) } else { Projection::Undefined })
}
