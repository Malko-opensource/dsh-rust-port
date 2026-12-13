#![allow(non_snake_case, unused_variables, dead_code)]
mod body_credentialKeyScope {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: &[u16]) -> Vec<u16> {
    return crate::scalar_ops::slice(p___wire_field0, f64::from_bits(0x0000000000000000), Some(crate::scalar_ops::index(p___wire_field0, &[47u16][..], false))).to_vec();
}


}
pub fn f_credentialKeyScope(p_key: &crate::brands::port_types_5604d20d437f::T_CredentialKey) -> Vec<u16> {
    body_credentialKeyScope::f___wire_fieldbody((p_key).value().0.as_slice())
}

mod body_credentialKeyId {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: &[u16]) -> Vec<u16> {
    return crate::scalar_ops::slice(p___wire_field0, (crate::scalar_ops::index(p___wire_field0, &[47u16][..], false) + f64::from_bits(0x3ff0000000000000)), None).to_vec();
}


}
pub fn f_credentialKeyId(p_key: &crate::brands::port_types_5604d20d437f::T_CredentialKey) -> Vec<u16> {
    body_credentialKeyId::f___wire_fieldbody((p_key).value().0.as_slice())
}
