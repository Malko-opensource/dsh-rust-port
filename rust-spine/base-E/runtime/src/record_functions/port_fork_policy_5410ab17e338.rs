#![allow(non_snake_case, unused_variables, dead_code)]
mod body_modeAllowsSessionWrite {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: &[u16]) -> bool {
    return (p___wire_field0 == &[119u16, 114u16, 105u16, 116u16, 101u16][..]);
}


}
pub fn f_modeAllowsSessionWrite(p_mode: &crate::contracts::port_fork_policy_5410ab17e338::T_ViewerSessionMode) -> bool {
    body_modeAllowsSessionWrite::f___wire_fieldbody(&((p_mode).as_str().encode_utf16().collect::<Vec<u16>>()))
}
