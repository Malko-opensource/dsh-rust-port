#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_domainTable(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(Projection::Object(vec![("valueSchema", borrowed(value))]))
}
