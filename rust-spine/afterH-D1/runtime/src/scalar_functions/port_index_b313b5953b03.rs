#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_inOrder(p_term: &[u16], p_text: &[u16]) -> bool {
    let mut v_at = f64::from_bits(0x0000000000000000);
    {
        let iterable = p_term;
        for it_char in crate::scalar_ops::code_points(iterable) {
            v_at = crate::scalar_ops::index_from(p_text, it_char, v_at, false);
            if (v_at == f64::from_bits(0xbff0000000000000)) {
                return false;
            }
            v_at += ((it_char).len() as f64);
        }
    }
    return true;
}

