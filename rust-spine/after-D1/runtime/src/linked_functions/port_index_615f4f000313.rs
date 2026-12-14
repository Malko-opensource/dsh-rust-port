#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_10032(p_value: f64) -> bool {
    return (((!crate::scalar_ops::integer(p_value)) || (p_value < f64::from_bits(0x3ff0000000000000))) || (p_value > crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS));
}

pub(crate) fn f_linked_expression_at_10123(p_providerId: &[u16], p_name: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[108u16, 115u16, 112u16, 45u16, 115u16, 116u16, 100u16, 105u16, 111u16, 58u16, 32u16, 115u16, 101u16, 114u16, 118u16, 101u16, 114u16, 115u16, 46u16][..]); template_units.extend_from_slice(p_providerId); template_units.extend_from_slice(&[46u16][..]); template_units.extend_from_slice(p_name); template_units.extend_from_slice(&[32u16, 109u16, 117u16, 115u16, 116u16, 32u16, 98u16, 101u16, 32u16, 97u16, 32u16, 112u16, 111u16, 115u16, 105u16, 116u16, 105u16, 118u16, 101u16, 32u16, 105u16, 110u16, 116u16, 101u16, 103u16, 101u16, 114u16, 32u16, 110u16, 111u16, 32u16, 103u16, 114u16, 101u16, 97u16, 116u16, 101u16, 114u16, 32u16, 116u16, 104u16, 97u16, 110u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text(crate::scalar_declarations::port_index_50088bb7af31::C_MAX_TIMER_DELAY_MS).encode_utf16()); template_units };
}

