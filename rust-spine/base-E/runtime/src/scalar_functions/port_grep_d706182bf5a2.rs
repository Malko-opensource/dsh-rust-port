#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_GREP_MAX_MATCHES: f64 = f64::from_bits(0x406f400000000000);

pub const C_GREP_MAX_LINE_BYTES: f64 = f64::from_bits(0x409f400000000000);

pub(crate) fn f_matchNoun(p_count: f64) -> Vec<u16> {
    return (if (p_count == f64::from_bits(0x3ff0000000000000)) { (&[109u16, 97u16, 116u16, 99u16, 104u16][..]).to_vec() } else { (&[109u16, 97u16, 116u16, 99u16, 104u16, 101u16, 115u16][..]).to_vec() });
}

