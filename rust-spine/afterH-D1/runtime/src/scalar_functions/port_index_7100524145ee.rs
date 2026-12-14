#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_name: &[u16] = &[116u16, 111u16, 111u16, 108u16, 45u16, 115u16, 116u16, 114u16, 45u16, 114u16, 101u16, 112u16, 108u16, 97u16, 99u16, 101u16, 45u16, 101u16, 100u16, 105u16, 116u16, 111u16, 114u16];

pub(crate) fn f_codepointCompare(p_left: &[u16], p_right: &[u16]) -> f64 {
    return (if (p_left < p_right) { f64::from_bits(0xbff0000000000000) } else { (if (p_left > p_right) { f64::from_bits(0x3ff0000000000000) } else { f64::from_bits(0x0000000000000000) }) });
}

