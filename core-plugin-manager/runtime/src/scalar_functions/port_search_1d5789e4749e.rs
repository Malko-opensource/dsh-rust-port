#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_DEFAULT_FILE_SEARCH_MAX_RESULTS: f64 = f64::from_bits(0x4034000000000000);

pub const C_DEFAULT_FILE_SEARCH_MAX_ENTRIES: f64 = f64::from_bits(0x40e86a0000000000);

pub(crate) fn f_visibleForGlobalQuery(p_path: &[u16], p_query: &[u16]) -> bool {
    if ((p_query).starts_with(&[46u16][..]) || (crate::scalar_ops::index(p_query, &[47u16, 46u16][..], false) >= 0.0)) {
        return true;
    }
    return (!(crate::scalar_ops::split_units(p_path, &[47u16][..])).iter().any(|piece_segment| (piece_segment.as_slice()).starts_with(&[46u16][..])));
}

pub(crate) fn f_compareText(p_left: &[u16], p_right: &[u16]) -> f64 {
    return (if (p_left < p_right) { f64::from_bits(0xbff0000000000000) } else { (if (p_left > p_right) { f64::from_bits(0x3ff0000000000000) } else { f64::from_bits(0x0000000000000000) }) });
}

