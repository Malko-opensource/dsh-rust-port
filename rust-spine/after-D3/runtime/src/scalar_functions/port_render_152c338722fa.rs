#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

const C_SYSTEM_REMINDER_CLOSE: &[u16] = &[60u16, 47u16, 115u16, 121u16, 115u16, 116u16, 101u16, 109u16, 45u16, 114u16, 101u16, 109u16, 105u16, 110u16, 100u16, 101u16, 114u16, 62u16];

pub const C_USER_GLOBAL_DIRECTORY: &[u16] = &[117u16, 115u16, 101u16, 114u16, 45u16, 103u16, 108u16, 111u16, 98u16, 97u16, 108u16];

pub const C_AGENTS_GLOBAL_DIRECTORY: &[u16] = &[97u16, 103u16, 101u16, 110u16, 116u16, 115u16, 45u16, 103u16, 108u16, 111u16, 98u16, 97u16, 108u16];

const C_SCOPE_SEPARATOR: &[u16] = &[0u16];

pub const C_USER_GLOBAL_FILE: &[u16] = &[65u16, 71u16, 69u16, 78u16, 84u16, 83u16, 46u16, 109u16, 100u16];

pub(crate) fn f_byteLength(p_value: &[u16]) -> f64 {
    return crate::scalar_ops::utf8_byte_length(p_value);
}

pub(crate) fn f_escapeInstructionFrameBody(p_body: &[u16]) -> Vec<u16> {
    return crate::scalar_pattern::replace_text(p_body, C_SYSTEM_REMINDER_CLOSE, &[60u16, 92u16, 47u16, 115u16, 121u16, 115u16, 116u16, 101u16, 109u16, 45u16, 114u16, 101u16, 109u16, 105u16, 110u16, 100u16, 101u16, 114u16, 62u16][..], true);
}

pub fn f_isUserGlobalDirectory(p_directory: &[u16]) -> bool {
    return ((p_directory == C_USER_GLOBAL_DIRECTORY) || (p_directory == C_AGENTS_GLOBAL_DIRECTORY));
}

pub fn f_instructionCandidateGroup(p_directory: &[u16]) -> Vec<u16> {
    return (if (p_directory == C_AGENTS_GLOBAL_DIRECTORY) { (C_USER_GLOBAL_DIRECTORY).to_vec() } else { (p_directory).to_vec() });
}

pub fn f_candidateScopeKey(p_directory: &[u16], p_candidateName: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_directory); template_units.extend_from_slice(C_SCOPE_SEPARATOR); template_units.extend_from_slice(p_candidateName); template_units };
}

pub(crate) fn f_isDisabledBudget(p_maxBytes: f64) -> bool {
    return ((p_maxBytes <= f64::from_bits(0x0000000000000000)) || (!(p_maxBytes).is_finite()));
}

