#![allow(non_snake_case, unused_variables, dead_code)]
mod body_jobDetail {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldready(p___wire_field0: bool, p___wire_field1: &[u16], p___wire_field2: bool, p___wire_field3: &[u16]) -> bool {
    return (p___wire_field2 || p___wire_field0);
}

pub fn f___wire_fieldbody(p___wire_field0: bool, p___wire_field1: &[u16], p___wire_field2: bool, p___wire_field3: &[u16]) -> Vec<u16> {
    return (if p___wire_field2 { (p___wire_field3).to_vec() } else { (p___wire_field1).to_vec() });
}


}
pub fn f_jobDetail(p_job: &crate::wire_records::port_view_2419c3ad2d56::T_JobView) -> crate::wire::MaybeMissing<Vec<u16>> {
    if body_jobDetail::f___wire_fieldready(super::value::present(&(p_job).f_detail).is_some(), super::value::present(&(p_job).f_detail).map(|v| (v).0.as_slice()).unwrap_or_default(), super::value::present(&(p_job).f_progress).is_some(), super::value::present(&(p_job).f_progress).map(|v| (v).0.as_slice()).unwrap_or_default()) { crate::wire::MaybeMissing::Present(body_jobDetail::f___wire_fieldbody(super::value::present(&(p_job).f_detail).is_some(), super::value::present(&(p_job).f_detail).map(|v| (v).0.as_slice()).unwrap_or_default(), super::value::present(&(p_job).f_progress).is_some(), super::value::present(&(p_job).f_progress).map(|v| (v).0.as_slice()).unwrap_or_default())) } else { crate::wire::MaybeMissing::Missing }
}
