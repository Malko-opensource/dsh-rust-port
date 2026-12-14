#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_expression_at_5490() -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[115u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16, 45u16, 114u16, 101u16, 102u16, 101u16, 114u16, 101u16, 110u16, 99u16, 101u16, 58u16, 32u16, 109u16, 97u16, 120u16, 82u16, 101u16, 102u16, 101u16, 114u16, 101u16, 110u16, 99u16, 101u16, 115u16, 32u16, 109u16, 117u16, 115u16, 116u16, 32u16, 110u16, 111u16, 116u16, 32u16, 101u16, 120u16, 99u16, 101u16, 101u16, 100u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text(crate::scalar_declarations::port_config_9af5f243f089::C_MAX_REFERENCES).encode_utf16()); template_units };
}

pub(crate) fn f_linked_callable_at_9874<'a>(p_record: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("record", super::LinkedProjection::Input(p_record))]))
}

pub(crate) fn f_linked_callable_at_12467<'a>(p_session: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_session,"id",false)?), super::LinkedProjection::Input(p_session)]))
}

pub(crate) fn f_linked_array_at_16595<'a>(p_omissions: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_omissions, "filter", "omissions.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_16612(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_16612(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(kind_in(value, 1)))
}

