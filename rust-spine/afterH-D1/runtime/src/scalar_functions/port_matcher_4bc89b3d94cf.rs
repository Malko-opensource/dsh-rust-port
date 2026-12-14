#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f_eventMatches(p_pattern: &[u16], p_event: &[u16]) -> bool {
    if (p_pattern == p_event) {
        return true;
    }
    if (p_pattern == &[42u16][..]) {
        return (!(p_event).starts_with(&[116u16, 101u16, 108u16, 101u16, 109u16, 101u16, 116u16, 114u16, 121u16, 46u16][..]));
    }
    return ((p_pattern).ends_with(&[46u16, 42u16][..]) && (p_event).starts_with((crate::scalar_ops::slice(p_pattern, f64::from_bits(0x0000000000000000), Some(f64::from_bits(0xbff0000000000000))).to_vec()).as_slice()));
}

