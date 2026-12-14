#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_bundleSelection(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok({ let left = field(field(required_field(value, "dsh", &[100, 115, 104])?, "profile", &[112, 114, 111, 102, 105, 108, 101]), "bundles", &[98, 117, 110, 100, 108, 101, 115]); if kind_in(left, 3) { Projection::Array(vec![]) } else { borrowed(left) } })
}

pub fn f_diagnosticVersion(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (kind_in(value, 16) && ((value.and_then(JsonRef::text).expect("string guard").0.len() as f64) <= (128f64))) { borrowed(value) } else { Projection::Undefined })
}
