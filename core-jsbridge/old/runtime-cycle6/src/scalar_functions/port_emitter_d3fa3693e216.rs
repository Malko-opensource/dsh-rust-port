#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x00\x02\x04\x06\x08\x0a]", &[0, 36, 37, 48, 58, 65, 91, 95, 96, 97, 123], true))
}

fn pattern_1() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x01\x03\x05\x07]", &[0, 36, 37, 65, 91, 95, 96, 97, 123], true))
}

fn pattern_2() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x01\x05\x07\x09][\x01\x03\x05\x07\x09]*\z", &[0, 36, 37, 48, 58, 65, 91, 95, 96, 97, 123], true))
}

pub(crate) fn f_packageExportSpecifier(p_packageName: &[u16], p_subpath: &[u16]) -> Vec<u16> {
    return (if (p_subpath == &[46u16][..]) { (p_packageName).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_packageName); template_units.extend_from_slice((crate::scalar_ops::slice(p_subpath, f64::from_bits(0x3ff0000000000000), None).to_vec()).as_slice()); template_units } });
}

pub(crate) fn f_safeIdentifier(p_name: &[u16]) -> Vec<u16> {
    let v_normalized = pattern_0().replace(p_name, &[95u16][..], true);
    if pattern_1().test(v_normalized.as_slice()) {
        return (v_normalized.as_slice()).to_vec();
    }
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[95u16][..]); template_units.extend_from_slice(v_normalized.as_slice()); template_units };
}

pub(crate) fn f_quote(p_value: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[39u16][..]); template_units.extend_from_slice((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_value, &[92u16][..], &[92u16, 92u16][..], true)).as_slice(), &[39u16][..], &[92u16, 39u16][..], true)).as_slice(), &[10u16][..], &[92u16, 110u16][..], true)).as_slice(), &[13u16][..], &[92u16, 114u16][..], true)).as_slice()); template_units.extend_from_slice(&[39u16][..]); template_units };
}

pub(crate) fn f_renderRemotePropertyName(p_name: &[u16]) -> Vec<u16> {
    return (if pattern_2().test(p_name) { (p_name).to_vec() } else { f_quote(p_name) });
}

