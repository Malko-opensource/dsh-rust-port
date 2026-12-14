#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_expression_at_8990() -> super::LinkedValue {
    return super::LinkedValue::Array(vec![super::LinkedValue::Text((&[64u16, 100u16, 101u16, 101u16, 112u16, 115u16, 101u16, 101u16, 107u16, 45u16, 97u16, 105u16, 47u16, 100u16, 115u16, 104u16][..]).to_vec()), super::LinkedValue::Text((crate::scalar_functions::port_core_package_set_b2fd8975a431::C_DESKTOP_HOST_PACKAGE).to_vec())]);
}

pub(crate) fn f_linked_callable_at_2064(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((((text_is(value, &[])) || (text_is(value, &[46]))) || (text_is(value, &[46, 46]))))
}

