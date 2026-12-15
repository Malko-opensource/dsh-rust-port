#![allow(non_snake_case, unused_variables, dead_code)]
mod body_typertPackageKey {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: &[u16], p___wire_field1: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p___wire_field0); template_units.extend_from_slice(&[35u16][..]); template_units.extend_from_slice(p___wire_field1); template_units };
}


}
pub fn f_typertPackageKey(p_packageName: &[u16], p_face: &crate::contracts::port_types_5a676658b5d4::T_TypertFace) -> Vec<u16> {
    body_typertPackageKey::f___wire_fieldbody(p_packageName, &((p_face).as_str().encode_utf16().collect::<Vec<u16>>()))
}
