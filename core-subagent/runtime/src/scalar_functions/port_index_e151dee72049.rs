#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_BUNDLED_SKILL_RANK: f64 = f64::from_bits(0x4082c00000000000);

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x03\x05]+(?:[\x01][\x03\x05]+)*\z", &[0, 45, 46, 48, 58, 97, 123], false))
}

pub fn f_isSkillName(p_name: &[u16]) -> bool {
    return pattern_0().test(p_name);
}

pub(crate) fn f_escapeAttr(p_value: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_value, &[38u16][..], &[38u16, 97u16, 109u16, 112u16, 59u16][..], true)).as_slice(), &[34u16][..], &[38u16, 113u16, 117u16, 111u16, 116u16, 59u16][..], true)).as_slice(), &[60u16][..], &[38u16, 108u16, 116u16, 59u16][..], true);
}

pub fn f_escapeText(p_value: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_value, &[38u16][..], &[38u16, 97u16, 109u16, 112u16, 59u16][..], true)).as_slice(), &[60u16][..], &[38u16, 108u16, 116u16, 59u16][..], true)).as_slice(), &[62u16][..], &[38u16, 103u16, 116u16, 59u16][..], true);
}

pub(crate) fn f_compareCodePoints(p_left: &[u16], p_right: &[u16]) -> f64 {
    if (p_left < p_right) {
        return f64::from_bits(0xbff0000000000000);
    }
    if (p_left > p_right) {
        return f64::from_bits(0x3ff0000000000000);
    }
    return f64::from_bits(0x0000000000000000);
}

