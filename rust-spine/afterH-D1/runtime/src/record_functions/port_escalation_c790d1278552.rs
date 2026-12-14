#![allow(non_snake_case, unused_variables, dead_code)]
mod body_sandboxDenialMarker {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[91u16, 115u16, 97u16, 110u16, 100u16, 98u16, 111u16, 120u16, 58u16, 32u16, 102u16, 105u16, 108u16, 101u16, 32u16, 97u16, 99u16, 99u16, 101u16, 115u16, 115u16, 32u16, 100u16, 101u16, 110u16, 105u16, 101u16, 100u16, 32u16, 117u16, 110u16, 100u16, 101u16, 114u16, 32u16][..]); template_units.extend_from_slice(p___wire_field0); template_units.extend_from_slice(&[32u16, 109u16, 111u16, 100u16, 101u16, 93u16][..]); template_units };
}


}
pub fn f_sandboxDenialMarker(p_mode: &crate::contracts::port_index_445cce11aec6::T_SandboxMode) -> Vec<u16> {
    body_sandboxDenialMarker::f___wire_fieldbody(&((p_mode).as_str().encode_utf16().collect::<Vec<u16>>()))
}
