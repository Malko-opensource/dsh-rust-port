#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x00\x02\x04\x06\x08\x0a]", &[0, 45, 46, 48, 58, 65, 91, 95, 96, 97, 123], false))
}

pub(crate) fn f_safeSessionIdSegment(p_id: &[u16]) -> Vec<u16> {
    return pattern_0().replace(p_id, &[95u16][..], true);
}

pub fn f_sessionLogZipFilename(p_sessionId: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[100u16, 115u16, 104u16, 45u16, 115u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16, 45u16][..]); template_units.extend_from_slice((f_safeSessionIdSegment(p_sessionId)).as_slice()); template_units.extend_from_slice(&[46u16, 122u16, 105u16, 112u16][..]); template_units };
}

