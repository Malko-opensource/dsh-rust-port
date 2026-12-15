#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_isWhitespace(p_c: &[u16]) -> bool {
    return ((((p_c == &[32u16][..]) || (p_c == &[10u16][..])) || (p_c == &[13u16][..])) || (p_c == &[9u16][..]));
}

pub(crate) fn f_isHex(p_c: &[u16]) -> bool {
    return ((((p_c >= &[48u16][..]) && (p_c <= &[57u16][..])) || ((p_c >= &[97u16][..]) && (p_c <= &[102u16][..]))) || ((p_c >= &[65u16][..]) && (p_c <= &[70u16][..])));
}

