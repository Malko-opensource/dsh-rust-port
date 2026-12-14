#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_DESKTOP_PACKAGE_SET_FILE: &[u16] = &[100u16, 101u16, 115u16, 107u16, 116u16, 111u16, 112u16, 45u16, 112u16, 97u16, 99u16, 107u16, 97u16, 103u16, 101u16, 115u16, 46u16, 106u16, 115u16, 111u16, 110u16];

pub const C_DESKTOP_PACKAGES_DIR: &[u16] = &[100u16, 101u16, 115u16, 107u16, 116u16, 111u16, 112u16, 45u16, 112u16, 97u16, 99u16, 107u16, 97u16, 103u16, 101u16, 115u16];

pub const C_DESKTOP_HOST_PACKAGE: &[u16] = &[64u16, 100u16, 101u16, 101u16, 112u16, 115u16, 101u16, 101u16, 107u16, 45u16, 97u16, 105u16, 47u16, 100u16, 115u16, 104u16, 45u16, 100u16, 101u16, 115u16, 107u16, 116u16, 111u16, 112u16, 45u16, 104u16, 111u16, 115u16, 116u16];

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01\x03\x05\x07\x09\x0b]", &[0, 36, 37, 40, 44, 46, 47, 63, 64, 91, 95, 123, 126], true))
}

pub(crate) fn f_escapeRegExp(p_value: &[u16]) -> Vec<u16> {
    return pattern_0().replace(p_value, &[92u16, 36u16, 38u16][..], true);
}

