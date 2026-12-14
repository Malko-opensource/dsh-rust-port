#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_name: &[u16] = &[116u16, 111u16, 111u16, 108u16, 45u16, 98u16, 97u16, 115u16, 104u16, 45u16, 112u16, 101u16, 114u16, 115u16, 105u16, 115u16, 116u16, 101u16, 110u16, 116u16];

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"(?:[\x03]{0,1}[\x01])+\z", &[0, 10, 11, 13, 14], false))
}

pub(crate) fn f_quoteForBash(p_value: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[36u16, 39u16][..]); template_units.extend_from_slice((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_value, &[92u16][..], &[92u16, 92u16][..], true)).as_slice(), &[39u16][..], &[92u16, 39u16][..], true)).as_slice(), &[13u16][..], &[92u16, 114u16][..], true)).as_slice(), &[10u16][..], &[92u16, 110u16][..], true)).as_slice()); template_units.extend_from_slice(&[39u16][..]); template_units };
}

pub(crate) fn f_trimTrailingNewline(p_text: &[u16]) -> Vec<u16> {
    return pattern_0().replace(p_text, (&[] as &[u16]), false);
}

