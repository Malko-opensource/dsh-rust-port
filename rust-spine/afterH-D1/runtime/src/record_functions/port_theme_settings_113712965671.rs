#![allow(non_snake_case, unused_variables, dead_code)]
mod body_fontFamilyVariable {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[45u16, 45u16, 100u16, 115u16, 104u16, 45u16, 102u16, 111u16, 110u16, 116u16, 45u16, 102u16, 97u16, 109u16, 105u16, 108u16, 121u16, 45u16][..]); template_units.extend_from_slice(p___wire_field0); template_units };
}


}
pub fn f_fontFamilyVariable(p_kind: &crate::contracts::port_theme_settings_113712965671::T_FontRole) -> Vec<u16> {
    body_fontFamilyVariable::f___wire_fieldbody(&((p_kind).as_str().encode_utf16().collect::<Vec<u16>>()))
}
