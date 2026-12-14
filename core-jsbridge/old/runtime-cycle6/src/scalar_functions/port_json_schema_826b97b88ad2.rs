#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_diagnosticPath(p_path: &[u16]) -> Vec<u16> {
    return (if (p_path == (&[] as &[u16])) { (&[97u16, 114u16, 103u16, 117u16, 109u16, 101u16, 110u16, 116u16, 115u16][..]).to_vec() } else { (p_path).to_vec() });
}

pub(crate) fn f_propertyPath(p_path: &[u16], p_key: &[u16]) -> Vec<u16> {
    return (if (p_path == (&[] as &[u16])) { (p_key).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_path); template_units.extend_from_slice(&[46u16][..]); template_units.extend_from_slice(p_key); template_units } });
}

