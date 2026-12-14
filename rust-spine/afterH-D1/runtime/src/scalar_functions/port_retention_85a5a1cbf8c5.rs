#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_textSlice(p_text: &[u16], p_length: f64, p_tail: bool) -> Vec<u16> {
    let mut v_cut = (if p_tail { (((p_text).len() as f64) - p_length) } else { p_length });
    let v_previous = crate::scalar_ops::char_code_at(p_text, (v_cut - f64::from_bits(0x3ff0000000000000)));
    let v_current = crate::scalar_ops::char_code_at(p_text, v_cut);
    if ((((v_previous >= f64::from_bits(0x40eb000000000000)) && (v_previous <= f64::from_bits(0x40eb7fe000000000))) && (v_current >= f64::from_bits(0x40eb800000000000))) && (v_current <= f64::from_bits(0x40ebffe000000000))) {
        v_cut += (if p_tail { f64::from_bits(0x3ff0000000000000) } else { f64::from_bits(0xbff0000000000000) });
    }
    return (if p_tail { crate::scalar_ops::slice(p_text, v_cut, None).to_vec() } else { crate::scalar_ops::slice(p_text, f64::from_bits(0x0000000000000000), Some(v_cut)).to_vec() });
}

