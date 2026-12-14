#![allow(non_snake_case, unused_variables, dead_code)]
mod body_modelRouteKey {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: &[u16], p___wire_field1: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p___wire_field0); template_units.extend_from_slice(&[0u16][..]); template_units.extend_from_slice(p___wire_field1); template_units };
}


}
pub fn f_modelRouteKey(p_route: &crate::wire_records::port_model_selection_34b465487ef7::T_AllowedModelRoute) -> Vec<u16> {
    body_modelRouteKey::f___wire_fieldbody((&(p_route).f_provider).0.as_slice(), (&(p_route).f_model).0.as_slice())
}

mod body_hasDelegationModelRequest {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: bool, p___wire_field1: bool, p___wire_field2: bool) -> bool {
    return (((!p___wire_field0) || (!p___wire_field1)) || (!p___wire_field2));
}


}
pub fn f_hasDelegationModelRequest(p_request: &crate::wire_records::port_model_selection_34b465487ef7::T_DelegationModelRequest) -> bool {
    body_hasDelegationModelRequest::f___wire_fieldbody((&(p_request).f_provider).is_missing(), (&(p_request).f_model).is_missing(), (&(p_request).f_reasoning_effort).is_missing())
}
