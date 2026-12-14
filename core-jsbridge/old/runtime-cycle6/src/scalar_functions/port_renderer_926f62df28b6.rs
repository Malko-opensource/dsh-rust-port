#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A(?:[\x01\x05\x07\x09][\x01\x03\x05\x07\x09]*|[\x03]+)\z", &[0, 36, 37, 48, 58, 65, 91, 95, 96, 97, 123], true))
}

pub(crate) fn f_quote(p_value: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[39u16][..]); template_units.extend_from_slice((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_value, &[92u16][..], &[92u16, 92u16][..], true)).as_slice(), &[39u16][..], &[92u16, 39u16][..], true)).as_slice(), &[10u16][..], &[92u16, 110u16][..], true)).as_slice()); template_units.extend_from_slice(&[39u16][..]); template_units };
}

pub(crate) fn f_escapeTemplate(p_value: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_value, &[92u16][..], &[92u16, 92u16][..], true)).as_slice(), &[96u16][..], &[92u16, 96u16][..], true)).as_slice(), &[36u16, 123u16][..], &[92u16, 36u16, 123u16][..], true);
}

pub(crate) fn f_renderPropertyName(p_name: &[u16]) -> Vec<u16> {
    if ((p_name).starts_with(&[91u16][..]) && (p_name).ends_with(&[93u16][..])) {
        return (p_name).to_vec();
    }
    if pattern_0().test(p_name) {
        return (p_name).to_vec();
    }
    return f_quote(p_name);
}

