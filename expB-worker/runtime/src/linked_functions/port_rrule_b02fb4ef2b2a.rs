#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

fn f_linked_import_0(a0: f64, a1: f64, a2: f64) -> f64 { crate::scalar_functions::port_rrule_b02fb4ef2b2a::f_floorStep(a0, a1, a2) }

fn f_linked_import_1(a0: f64) -> f64 { crate::scalar_functions::port_rrule_b02fb4ef2b2a::f_dayOf(a0) }

fn f_linked_import_2(a0: f64, a1: f64) -> f64 { crate::scalar_functions::port_rrule_b02fb4ef2b2a::f_weekStartDay(a0, a1) }

pub(crate) fn f_linked_expression_at_21996(p_start: f64, p_wall: f64, p_interval: f64, p_DAY_MS: f64) -> f64 {
    return (f_linked_import_0(f_linked_import_1(p_start), f_linked_import_1(p_wall), p_interval) * p_DAY_MS);
}

pub(crate) fn f_linked_expression_at_22084(p_start: f64, p_weekStart: f64, p_wall: f64, p_interval: f64, p_DAY_MS: f64) -> f64 {
    return (f_linked_import_0(f_linked_import_2(f_linked_import_1(p_start), p_weekStart), f_linked_import_2(f_linked_import_1(p_wall), p_weekStart), (f64::from_bits(0x401c000000000000) * p_interval)) * p_DAY_MS);
}

