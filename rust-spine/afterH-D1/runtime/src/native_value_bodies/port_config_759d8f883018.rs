#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_resolveOptions(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("providerId", borrowed(required_field(value, "providerId", &[112, 114, 111, 118, 105, 100, 101, 114, 73, 100])?)), ("timeoutMs", borrowed(required_field(value, "timeoutMs", &[116, 105, 109, 101, 111, 117, 116, 77, 115])?)), ("maxRequestBytes", borrowed(required_field(value, "maxRequestBytes", &[109, 97, 120, 82, 101, 113, 117, 101, 115, 116, 66, 121, 116, 101, 115])?)), ("maxDurationSeconds", borrowed(required_field(value, "maxDurationSeconds", &[109, 97, 120, 68, 117, 114, 97, 116, 105, 111, 110, 83, 101, 99, 111, 110, 100, 115])?)), ("maxResponseBytes", borrowed(required_field(value, "maxResponseBytes", &[109, 97, 120, 82, 101, 115, 112, 111, 110, 115, 101, 66, 121, 116, 101, 115])?))]))
}
