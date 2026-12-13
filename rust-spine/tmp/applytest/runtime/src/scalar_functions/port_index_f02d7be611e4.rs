#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_name: &[u16] = &[116u16, 111u16, 111u16, 108u16, 45u16, 112u16, 119u16, 115u16, 104u16, 45u16, 112u16, 101u16, 114u16, 115u16, 105u16, 115u16, 116u16, 101u16, 110u16, 116u16];

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x03]{0,1}[\x01]\z", &[0, 10, 11, 13, 14], false))
}

pub(crate) fn f_quoteForPwsh(p_value: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_value, &[96u16][..], &[96u16, 96u16][..], true)).as_slice(), &[34u16][..], &[96u16, 34u16][..], true)).as_slice(), &[36u16][..], &[96u16, 36u16][..], true)).as_slice(), &[13u16][..], (&[] as &[u16]), true)).as_slice(), &[10u16][..], &[96u16, 110u16][..], true)).as_slice(), &[27u16][..], &[96u16, 101u16][..], true);
}

pub(crate) fn f_trimTrailingNewline(p_text: &[u16]) -> Vec<u16> {
    return pattern_0().replace(p_text, (&[] as &[u16]), false);
}

