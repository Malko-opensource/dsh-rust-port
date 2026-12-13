#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

fn f_linked_import_0(a0: &[u16]) -> f64 { crate::scalar_functions::port_index_3be6c00860e9::f_newlineCount(a0) }

pub(crate) fn f_linked_expression_at_18322(p_source: &[u16]) -> super::LinkedValue {
    return super::LinkedValue::Object(vec![("length", super::LinkedValue::Number(f_linked_import_0(p_source)))]);
}

pub(crate) fn f_linked_callable_at_19208<'a>(p_resource: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_resource,"id",false)?), super::LinkedProjection::Input(super::linked_property(p_resource,"rev",false)?)]))
}

pub(crate) fn f_linked_callable_at_21003<'a>(p_record: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("id", super::LinkedProjection::Input(super::linked_property(super::linked_property(p_record,"entry",false)?,"id",false)?)), ("rev", super::LinkedProjection::Input(super::linked_property(super::linked_property(p_record,"entry",false)?,"rev",false)?)), ("clientPath", super::LinkedProjection::Input(super::linked_property(super::linked_property(p_record,"meta",false)?,"clientPath",false)?)), ("fileName", super::LinkedProjection::Value(super::LinkedValue::Text(vec![99, 108, 105, 101, 110, 116, 46, 106, 115]))), ("bundle", super::LinkedProjection::Input(super::linked_property(p_record,"bundle",false)?))]))
}

pub(crate) fn f_linked_array_at_16661<'a>(p_parsed: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_parsed, "sources", &[115, 111, 117, 114, 99, 101, 115])?, "some", "parsed.sources.some")?;
    for item in iterator { if f_linked_callable_at_16681(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_16681(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(kind_in(value, 16)))
}

pub(crate) fn f_linked_array_at_16762<'a>(p_parsed: Option<JsonRef<'a>>) -> Result<bool, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_parsed, "names", &[110, 97, 109, 101, 115])?, "some", "parsed.names.some")?;
    for item in iterator { if f_linked_callable_at_16780(Some(item))? { return Ok(true); } }
    Ok(false)
}

pub(crate) fn f_linked_callable_at_16780(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(kind_in(value, 16)))
}

pub(crate) fn f_linked_array_at_26637<'a>(p_graph: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_graph, "batches", &[98, 97, 116, 99, 104, 101, 115])?, "filter", "graph.batches.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_26658(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_26658(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "phase", &[112, 104, 97, 115, 101])?, &[98, 111, 111, 116, 115, 116, 114, 97, 112])))
}

pub(crate) fn f_linked_array_at_26718<'a>(p_graph: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(crate::native_predicates::required_field(p_graph, "batches", &[98, 97, 116, 99, 104, 101, 115])?, "filter", "graph.batches.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_26739(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_26739(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok((text_is(required_field(value, "phase", &[112, 104, 97, 115, 101])?, &[97, 112, 112, 108, 105, 99, 97, 116, 105, 111, 110])))
}

pub(crate) fn f_linked_callable_at_36494(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(kind_in(value, 1)))
}

