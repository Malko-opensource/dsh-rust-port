#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_2() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x01\x03\x05\x07\x09\x0b]+\z", &[0, 36, 37, 45, 47, 48, 58, 65, 91, 95, 96, 97, 123], false))
}

fn pattern_3() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x02][\x11][\x13][\x0d][\x07][\x10][\x05][\x0f][\x09][\x0d][\x11][\x02][\x0b][\x09][\x04][\x02][\x0b][\x09][\x04][\x01][\x00-\x01\x03-\x14]+[\x01][\x06][\x01][\x11][\x10]\z", &[0, 46, 47, 48, 98, 99, 100, 101, 102, 105, 106, 108, 109, 112, 113, 114, 115, 116, 117, 121, 122], false))
}

pub(crate) fn f_isRemoteSegment(p_value: &[u16]) -> bool {
    return (((p_value != &[46u16][..]) && (p_value != &[46u16, 46u16][..])) && pattern_2().test(p_value));
}

pub(crate) fn f_packageExportSpecifier(p_packageName: &[u16], p_subpath: &[u16]) -> Vec<u16> {
    return (if (p_subpath == &[46u16][..]) { (p_packageName).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_packageName); template_units.extend_from_slice((crate::scalar_ops::slice(p_subpath, f64::from_bits(0x3ff0000000000000), None).to_vec()).as_slice()); template_units } });
}

pub(crate) fn f_isStandardLibraryFile(p_file: &[u16]) -> bool {
    let v_base = crate::scalar_pattern::replace_text(p_file, &[92u16][..], &[47u16][..], true);
    return pattern_3().test(v_base.as_slice());
}

pub(crate) fn f_slash(p_value: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text(p_value, &[92u16][..], &[47u16][..], true);
}

