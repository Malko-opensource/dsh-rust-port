#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_configOf(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if crate::native_predicates::port_collect_0b257686ec44::f_objectLike(value)? { Projection::borrow(field(value, "Config", &[67, 111, 110, 102, 105, 103])) } else { Projection::Undefined })
}
