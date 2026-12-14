#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_2243(p_applicationId: f64) -> bool {
    return ((p_applicationId != f64::from_bits(0x0000000000000000)) && (p_applicationId != crate::scalar_functions::port_schema_2e0d759ada2f::C_SESSION_QUERY_SQLITE_APPLICATION_ID));
}

pub(crate) fn f_linked_expression_at_2602(p_applicationId: f64) -> bool {
    return (p_applicationId == crate::scalar_functions::port_schema_2e0d759ada2f::C_SESSION_QUERY_SQLITE_APPLICATION_ID);
}

pub(crate) fn f_linked_expression_at_2719(p_version: f64) -> bool {
    return (p_version != crate::scalar_functions::port_schema_2e0d759ada2f::C_SESSION_QUERY_SQLITE_SCHEMA_VERSION);
}

pub(crate) fn f_linked_expression_at_4061() -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[80u16, 82u16, 65u16, 71u16, 77u16, 65u16, 32u16, 97u16, 112u16, 112u16, 108u16, 105u16, 99u16, 97u16, 116u16, 105u16, 111u16, 110u16, 95u16, 105u16, 100u16, 32u16, 61u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text(crate::scalar_functions::port_schema_2e0d759ada2f::C_SESSION_QUERY_SQLITE_APPLICATION_ID).encode_utf16()); template_units };
}

pub(crate) fn f_linked_expression_at_5111() -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[80u16, 82u16, 65u16, 71u16, 77u16, 65u16, 32u16, 117u16, 115u16, 101u16, 114u16, 95u16, 118u16, 101u16, 114u16, 115u16, 105u16, 111u16, 110u16, 32u16, 61u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text(crate::scalar_functions::port_schema_2e0d759ada2f::C_SESSION_QUERY_SQLITE_SCHEMA_VERSION).encode_utf16()); template_units };
}

