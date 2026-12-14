#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f_storageBackendServiceKey(p_name: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[115u16, 116u16, 111u16, 114u16, 97u16, 103u16, 101u16, 46u16, 98u16, 97u16, 99u16, 107u16, 101u16, 110u16, 100u16, 46u16][..]); template_units.extend_from_slice(p_name); template_units };
}

