#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_storedAccessMode(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (text_is(value, &[97, 112, 112, 114, 111, 118, 97, 108])) { Projection::Text(&[115, 101, 108, 101, 99, 116, 101, 100]) } else { borrowed(value) })
}

pub fn f_viewerPluginsOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok({ let left = required_field(value, "viewerPlugins", &[118, 105, 101, 119, 101, 114, 80, 108, 117, 103, 105, 110, 115])?; if kind_in(left, 3) { Projection::Array(vec![]) } else { borrowed(left) } })
}
