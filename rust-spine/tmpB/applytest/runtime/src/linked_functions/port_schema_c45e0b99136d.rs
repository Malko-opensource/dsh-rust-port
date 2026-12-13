#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_3623(p_onDisk: f64) -> bool {
    return ((p_onDisk != f64::from_bits(0x0000000000000000)) && (p_onDisk != crate::scalar_functions::port_schema_c45e0b99136d::C_STORAGE_SQLITE_SCHEMA_VERSION));
}

pub(crate) fn f_linked_expression_at_3743(p_path: &[u16], p_onDisk: f64) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[115u16, 116u16, 111u16, 114u16, 97u16, 103u16, 101u16, 32u16, 100u16, 97u16, 116u16, 97u16, 98u16, 97u16, 115u16, 101u16, 32u16, 97u16, 116u16, 32u16, 34u16][..]); template_units.extend_from_slice(p_path); template_units.extend_from_slice(&[34u16, 32u16, 104u16, 97u16, 115u16, 32u16, 115u16, 99u16, 104u16, 101u16, 109u16, 97u16, 32u16, 118u16, 101u16, 114u16, 115u16, 105u16, 111u16, 110u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text(p_onDisk).encode_utf16()); template_units.extend_from_slice(&[44u16, 32u16, 105u16, 110u16, 99u16, 111u16, 109u16, 112u16, 97u16, 116u16, 105u16, 98u16, 108u16, 101u16, 32u16, 119u16, 105u16, 116u16, 104u16, 32u16, 116u16, 104u16, 105u16, 115u16, 32u16, 98u16, 117u16, 105u16, 108u16, 100u16, 32u16, 40u16][..]); template_units.extend(crate::scalar_ops::number_text(crate::scalar_functions::port_schema_c45e0b99136d::C_STORAGE_SQLITE_SCHEMA_VERSION).encode_utf16()); template_units.extend_from_slice(&[41u16][..]); template_units };
}

pub(crate) fn f_linked_expression_at_4451() -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[80u16, 82u16, 65u16, 71u16, 77u16, 65u16, 32u16, 117u16, 115u16, 101u16, 114u16, 95u16, 118u16, 101u16, 114u16, 115u16, 105u16, 111u16, 110u16, 32u16, 61u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text(crate::scalar_functions::port_schema_c45e0b99136d::C_STORAGE_SQLITE_SCHEMA_VERSION).encode_utf16()); template_units };
}

