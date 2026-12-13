#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x00\x02\x04\x06\x08\x0a\x0c\x0e\x10\x12\x14]", &[0, 9, 14, 32, 33, 160, 161, 5760, 5761, 8192, 8203, 8232, 8234, 8239, 8240, 8287, 8288, 12288, 12289, 65279, 65280], false))
}

pub(crate) fn f_hasNonWhitespace(p_text: &[u16]) -> bool {
    return pattern_0().test(p_text);
}

