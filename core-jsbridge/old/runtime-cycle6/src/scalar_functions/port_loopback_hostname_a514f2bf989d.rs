#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x01]{1,3}\z", &[0, 48, 58], false))
}

pub fn f_isLoopbackHostname(p_hostname: &[u16]) -> bool {
    if ((p_hostname == &[108u16, 111u16, 99u16, 97u16, 108u16, 104u16, 111u16, 115u16, 116u16][..]) || (p_hostname == &[91u16, 58u16, 58u16, 49u16, 93u16][..])) {
        return true;
    }
    let v_parts = crate::scalar_ops::split_units(p_hostname, &[46u16][..]);
    return (((((v_parts).len() as f64) == f64::from_bits(0x4010000000000000)) && (v_parts).get(0).is_some_and(|piece| piece.as_slice() == &[49u16, 50u16, 55u16][..])) && (v_parts).iter().all(|piece_part| (pattern_0().test(piece_part.as_slice()) && (crate::scalar_ops::number_from_units(piece_part.as_slice()) <= f64::from_bits(0x406fe00000000000)))));
}

