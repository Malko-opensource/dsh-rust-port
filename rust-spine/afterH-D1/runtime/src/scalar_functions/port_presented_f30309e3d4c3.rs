#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_PRESENT_OPEN_PATH: &[u16] = &[47u16, 97u16, 112u16, 105u16, 47u16, 112u16, 114u16, 101u16, 115u16, 101u16, 110u16, 116u16, 46u16, 111u16, 112u16, 101u16, 110u16];

pub const C_PRESENT_HOST_PATH: &[u16] = &[47u16, 97u16, 112u16, 105u16, 47u16, 112u16, 114u16, 101u16, 115u16, 101u16, 110u16, 116u16, 46u16, 104u16, 111u16, 115u16, 116u16];

pub fn f_basename(p_path: &[u16]) -> Vec<u16> {
    let v_at = crate::scalar_ops::max(&[crate::scalar_ops::index(p_path, &[47u16][..], true), crate::scalar_ops::index(p_path, &[92u16][..], true)]);
    return (if (v_at == f64::from_bits(0xbff0000000000000)) { (p_path).to_vec() } else { crate::scalar_ops::slice(p_path, (v_at + f64::from_bits(0x3ff0000000000000)), None).to_vec() });
}

