#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_bucketsFrom(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("uncachedInputTokens", borrowed(required_field(value, "inputTokens", &[105, 110, 112, 117, 116, 84, 111, 107, 101, 110, 115])?)), ("outputTokens", borrowed(required_field(value, "outputTokens", &[111, 117, 116, 112, 117, 116, 84, 111, 107, 101, 110, 115])?)), ("cacheReadTokens", { let left = required_field(value, "cacheReadTokens", &[99, 97, 99, 104, 101, 82, 101, 97, 100, 84, 111, 107, 101, 110, 115])?; if kind_in(left, 3) { Projection::Number(0f64) } else { borrowed(left) } }), ("cacheWriteTokens", { let left = required_field(value, "cacheWriteTokens", &[99, 97, 99, 104, 101, 87, 114, 105, 116, 101, 84, 111, 107, 101, 110, 115])?; if kind_in(left, 3) { Projection::Number(0f64) } else { borrowed(left) } })]))
}
