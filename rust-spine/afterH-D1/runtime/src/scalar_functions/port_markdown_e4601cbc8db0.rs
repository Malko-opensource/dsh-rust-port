#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x03][\x01]{0,1}", &[0, 10, 11, 13, 14], true))
}

fn pattern_1() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01]+\z", &[0, 10, 11], true))
}

pub(crate) fn f_quote(p_text: &[u16]) -> Vec<u16> {
    let v_normalized = pattern_1().replace((pattern_0().replace(p_text, &[10u16][..], true)).as_slice(), (&[] as &[u16]), false);
    return crate::scalar_ops::join_units(&((crate::scalar_ops::split_units(v_normalized.as_slice(), &[10u16][..])).iter().map(|piece_line| (if (piece_line.as_slice() == (&[] as &[u16])) { (&[62u16][..]).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[62u16, 32u16][..]); template_units.extend_from_slice(piece_line.as_slice()); template_units } })).collect::<Vec<Vec<u16>>>()), &[10u16][..]);
}

