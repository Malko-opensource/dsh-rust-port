#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f_truncateUnicodeCodePoints(p_value: &[u16], p_maximum: f64) -> Vec<u16> {
    let mut v_count = f64::from_bits(0x0000000000000000);
    let mut v_end = f64::from_bits(0x0000000000000000);
    {
        let iterable = p_value;
        for it_codePoint in crate::scalar_ops::code_points(iterable) {
            if (v_count == p_maximum) {
                return crate::scalar_ops::slice(p_value, f64::from_bits(0x0000000000000000), Some(v_end)).to_vec();
            }
            v_count += 1.0;
            v_end += ((it_codePoint).len() as f64);
        }
    }
    return (p_value).to_vec();
}

