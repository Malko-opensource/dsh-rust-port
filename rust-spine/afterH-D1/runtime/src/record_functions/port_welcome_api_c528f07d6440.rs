#![allow(non_snake_case, unused_variables, dead_code)]
mod body_needsWelcome {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: bool, p___wire_field1: bool) -> bool {
    return ((!p___wire_field0) && (!p___wire_field1));
}


}
pub fn f_needsWelcome(p_authentication: &crate::wire_records::port_welcome_api_c528f07d6440::T_WelcomeAuthentication) -> bool {
    body_needsWelcome::f___wire_fieldbody(*(&(p_authentication).f_loggedIn), *(&(p_authentication).f_hasApiKey))
}
