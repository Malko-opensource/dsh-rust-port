#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_OWNER_LOGIN_REQUIRED: &[u16] = &[111u16, 119u16, 110u16, 101u16, 114u16, 45u16, 108u16, 111u16, 103u16, 105u16, 110u16, 45u16, 114u16, 101u16, 113u16, 117u16, 105u16, 114u16, 101u16, 100u16];

pub const C_RELAY_UPGRADE_REQUIRED: &[u16] = &[114u16, 101u16, 108u16, 97u16, 121u16, 45u16, 117u16, 112u16, 103u16, 114u16, 97u16, 100u16, 101u16, 45u16, 114u16, 101u16, 113u16, 117u16, 105u16, 114u16, 101u16, 100u16];

pub fn f_identitySubjectLabel(p_subjectId: &[u16]) -> Vec<u16> {
    let v_trimmed = crate::scalar_ops::trim(p_subjectId).to_vec();
    let v_tail = crate::scalar_ops::slice(v_trimmed.as_slice(), (crate::scalar_ops::index(v_trimmed.as_slice(), &[58u16][..], true) + f64::from_bits(0x3ff0000000000000)), None).to_vec();
    return (if (v_tail.as_slice() == (&[] as &[u16])) { (v_trimmed.as_slice()).to_vec() } else { (v_tail.as_slice()).to_vec() });
}

