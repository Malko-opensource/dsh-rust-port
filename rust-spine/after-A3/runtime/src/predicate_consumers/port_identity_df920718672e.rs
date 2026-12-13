#![allow(non_snake_case,unused_parens)]
use super::*;

pub fn f_messageId(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    if ((((!(crate::native_predicates::port_identity_df920718672e::f_isRecord(value)?) || !(kind_in(field(value, "id", &[105, 100]), 16))) || !(kind_in(field(value, "role", &[114, 111, 108, 101]), 16))) || !(kind_in(field(value, "content", &[99, 111, 110, 116, 101, 110, 116]), 32))) || !(crate::native_predicates::port_identity_df920718672e::f_isRecord(field(value, "source", &[115, 111, 117, 114, 99, 101]))?)) { return Ok(Projection::Undefined); }
    Ok(Projection::borrow(field(value, "id", &[105, 100])))
}
