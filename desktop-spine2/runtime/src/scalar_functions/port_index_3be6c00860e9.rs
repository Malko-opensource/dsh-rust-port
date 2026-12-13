#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_chunkMapReference(p_fileName: &[u16], p_rev: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_fileName); template_units.extend_from_slice(&[46u16, 109u16, 97u16, 112u16, 63u16, 114u16, 101u16, 118u16, 61u16][..]); template_units.extend_from_slice(p_rev); template_units };
}

pub(crate) fn f_newlineCount(p_value: &[u16]) -> f64 {
    let mut v_count = f64::from_bits(0x0000000000000000);
    {
        let iterable = p_value;
        for it_char in crate::scalar_ops::code_points(iterable) {
            if (it_char == &[10u16][..]) {
                v_count += f64::from_bits(0x3ff0000000000000);
            }
        }
    }
    return v_count;
}

