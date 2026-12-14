#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_resolveRetention<'a>(args: &[Option<JsonRef<'a>>]) -> Result<Projection<'a>, PredicateError> {
    if !(kind_in(required_field(args.get(0).copied().flatten(), "retainTokens", &[114, 101, 116, 97, 105, 110, 84, 111, 107, 101, 110, 115])?, 1)) { return Ok(Projection::Object(vec![("retainTokens", borrowed(required_field(args.get(0).copied().flatten(), "retainTokens", &[114, 101, 116, 97, 105, 110, 84, 111, 107, 101, 110, 115])?))])); }
    if !(kind_in(required_field(args.get(0).copied().flatten(), "retainRatio", &[114, 101, 116, 97, 105, 110, 82, 97, 116, 105, 111])?, 1)) { return Ok(Projection::Object(vec![("retainRatio", borrowed(required_field(args.get(0).copied().flatten(), "retainRatio", &[114, 101, 116, 97, 105, 110, 82, 97, 116, 105, 111])?))])); }
    Ok(borrowed(args.get(1).copied().flatten()))
}
