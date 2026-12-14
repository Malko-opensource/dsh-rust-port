#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_ROOT_AGENT_NAME: &[u16] = &[108u16, 101u16, 97u16, 100u16];

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"\A[\x05][\x01\x03\x05]{0,31}\z", &[0, 45, 46, 48, 58, 97, 123], true))
}

pub fn f_isAgentName(p_value: &[u16]) -> bool {
    return (pattern_0().test(p_value) && (p_value != C_ROOT_AGENT_NAME));
}

pub fn f_parentAgentPath(p_path: &[u16]) -> Vec<u16> {
    let v_separator = crate::scalar_ops::index(p_path, &[47u16][..], true);
    return (if (v_separator < f64::from_bits(0x0000000000000000)) { ((&[] as &[u16])).to_vec() } else { crate::scalar_ops::slice(p_path, f64::from_bits(0x0000000000000000), Some(v_separator)).to_vec() });
}

