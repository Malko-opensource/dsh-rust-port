#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x05\x09][\x03][\x01\x07]", &[0, 47, 48, 58, 59, 65, 91, 92, 93, 97, 123], false))
}

fn pattern_1() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01\x03]+\z", &[0, 47, 48, 92, 93], false))
}

pub(crate) fn f_isWindowsStylePath(p_value: &[u16]) -> bool {
    return (pattern_0().test(p_value) || (p_value).starts_with(&[92u16, 92u16][..]));
}

pub fn f_isAbsoluteWorkspacePath(p_path: &[u16]) -> bool {
    return ((p_path).starts_with(&[47u16][..]) || f_isWindowsStylePath(p_path));
}

pub fn f_workspaceTitleOf(p_path: &[u16]) -> Vec<u16> {
    let v_trimmed = pattern_1().replace(p_path, (&[] as &[u16]), false);
    let v_separator = crate::scalar_ops::max(&[crate::scalar_ops::index(v_trimmed.as_slice(), &[47u16][..], true), crate::scalar_ops::index(v_trimmed.as_slice(), &[92u16][..], true)]);
    return crate::scalar_ops::slice(v_trimmed.as_slice(), (v_separator + f64::from_bits(0x3ff0000000000000)), None).to_vec();
}

