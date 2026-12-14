#![allow(non_snake_case,unused_parens,unused_variables)]
use super::*;

pub fn f_requireIdentityTenant(value: Option<JsonRef<'_>>) -> Result<Projection<'_>, PredicateError> {
    Ok(if (((text_is(required_field(value, "providerId", &[112, 114, 111, 118, 105, 100, 101, 114, 73, 100])?, &[])) || (text_is(required_field(value, "tenantId", &[116, 101, 110, 97, 110, 116, 73, 100])?, &[]))) || (text_is(required_field(value, "subjectId", &[115, 117, 98, 106, 101, 99, 116, 73, 100])?, &[]))) { Projection::Undefined } else { borrowed(value) })
}
