#![allow(non_snake_case, unused_variables, dead_code)]
mod body_formatWriteOutput {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: &[u16], p___wire_field1: &[u16]) -> Vec<u16> {
    let v_verb = (if (p___wire_field0 == &[99u16, 114u16, 101u16, 97u16, 116u16, 101u16][..]) { (&[67u16, 114u16, 101u16, 97u16, 116u16, 101u16, 100u16][..]).to_vec() } else { (&[85u16, 112u16, 100u16, 97u16, 116u16, 101u16, 100u16][..]).to_vec() });
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[60u16, 112u16, 97u16, 116u16, 104u16, 62u16][..]); template_units.extend_from_slice(p___wire_field1); template_units.extend_from_slice(&[60u16, 47u16, 112u16, 97u16, 116u16, 104u16, 62u16, 10u16, 60u16, 116u16, 121u16, 112u16, 101u16, 62u16, 102u16, 105u16, 108u16, 101u16, 60u16, 47u16, 116u16, 121u16, 112u16, 101u16, 62u16, 10u16, 60u16, 99u16, 111u16, 110u16, 116u16, 101u16, 110u16, 116u16, 62u16, 10u16][..]); template_units.extend_from_slice(v_verb.as_slice()); template_units.extend_from_slice(&[32u16, 102u16, 105u16, 108u16, 101u16, 10u16, 60u16, 47u16, 99u16, 111u16, 110u16, 116u16, 101u16, 110u16, 116u16, 62u16][..]); template_units };
}


}
pub fn f_formatWriteOutput(p_displayPath: &[u16], p_outcome: &crate::wire_records::port_types_abcc7d84842f::T_FsWriteOutcome) -> Vec<u16> {
    body_formatWriteOutput::f___wire_fieldbody(&((&(p_outcome).f_operation).wire_value().encode_utf16().collect::<Vec<u16>>()), p_displayPath)
}
