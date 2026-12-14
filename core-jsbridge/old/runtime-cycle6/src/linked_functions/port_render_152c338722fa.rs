#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

fn f_linked_import_4(a0: &[u16]) -> bool { crate::scalar_functions::port_render_152c338722fa::f_isUserGlobalDirectory(a0) }

fn f_linked_import_6(a0: &[u16]) -> f64 { crate::scalar_functions::port_render_152c338722fa::f_byteLength(a0) }

pub(crate) fn f_linked_expression_at_10240(p_scope: &[u16]) -> Vec<u16> {
    return (if f_linked_import_4(p_scope) { (&[84u16, 104u16, 101u16, 115u16, 101u16, 32u16, 117u16, 115u16, 101u16, 114u16, 45u16, 103u16, 108u16, 111u16, 98u16, 97u16, 108u16, 32u16, 105u16, 110u16, 115u16, 116u16, 114u16, 117u16, 99u16, 116u16, 105u16, 111u16, 110u16, 115u16, 32u16, 97u16, 112u16, 112u16, 108u16, 121u16, 32u16, 116u16, 111u16, 32u16, 97u16, 108u16, 108u16, 32u16, 119u16, 111u16, 114u16, 107u16, 46u16][..]).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[84u16, 104u16, 101u16, 115u16, 101u16, 32u16, 105u16, 110u16, 115u16, 116u16, 114u16, 117u16, 99u16, 116u16, 105u16, 111u16, 110u16, 115u16, 32u16, 97u16, 112u16, 112u16, 108u16, 121u16, 32u16, 116u16, 111u16, 32u16, 119u16, 111u16, 114u16, 107u16, 32u16, 117u16, 110u16, 100u16, 101u16, 114u16, 32u16, 96u16][..]); template_units.extend_from_slice(p_scope); template_units.extend_from_slice(&[96u16, 46u16][..]); template_units } });
}

pub(crate) fn f_linked_expression_at_15015(p_text: &[u16], p_maxBytes: f64) -> bool {
    return (f_linked_import_6(p_text) <= p_maxBytes);
}

pub(crate) fn f_linked_expression_at_15628(p_fullText: &[u16], p_maxBytes: f64) -> bool {
    return (f_linked_import_6(p_fullText) <= p_maxBytes);
}

pub(crate) fn f_linked_expression_at_16098(p_suffixText: &[u16], p_maxBytes: f64) -> bool {
    return (f_linked_import_6(p_suffixText) <= p_maxBytes);
}

pub(crate) fn f_linked_expression_at_17178(p_text: &[u16], p_maxBytes: f64) -> bool {
    return (f_linked_import_6(p_text) <= p_maxBytes);
}

pub(crate) fn f_linked_expression_at_17798(p_compactWithHeading: &[u16], p_maxBytes: f64) -> bool {
    return (f_linked_import_6(p_compactWithHeading) <= p_maxBytes);
}

pub(crate) fn f_linked_expression_at_18041(p_compactNotice: &[u16], p_maxBytes: f64) -> bool {
    return (f_linked_import_6(p_compactNotice) <= p_maxBytes);
}

pub(crate) fn f_linked_expression_at_21552(p_text: &[u16], p_maxBytes: f64) -> bool {
    return (f_linked_import_6(p_text) > (f64::from_bits(0x4000000000000000) * p_maxBytes));
}

pub(crate) fn f_linked_callable_at_12269<'a>(p_item: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(super::linked_property(p_item,"file",false)?,"absolutePath",false)?), super::LinkedProjection::Input(p_item)]))
}

pub(crate) fn f_linked_callable_at_15928<'a>(p_file: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("absolutePath", super::LinkedProjection::Input(super::linked_property(p_file,"absolutePath",false)?)), ("displayPath", super::LinkedProjection::Input(super::linked_property(p_file,"displayPath",false)?))]))
}

pub(crate) fn f_linked_callable_at_16564<'a>(p_file: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Object(vec![("absolutePath", super::LinkedProjection::Input(super::linked_property(p_file,"absolutePath",false)?)), ("displayPath", super::LinkedProjection::Input(super::linked_property(p_file,"displayPath",false)?))]))
}

pub(crate) fn f_linked_callable_at_20040<'a>(p_record: Option<crate::wire_json::JsonRef<'a>>) -> Result<super::LinkedProjection<'a>, super::LinkedReadError> {
    Ok(super::LinkedProjection::Array(vec![super::LinkedProjection::Input(super::linked_property(p_record,"absolutePath",false)?), super::LinkedProjection::Input(p_record)]))
}

