#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

fn f_linked_import_1(a0: f64, a1: f64) -> f64 { crate::scalar_functions::port_image_tokens_17a88a378f02::f_intDiv(a0, a1) }

fn f_linked_import_3(a0: f64, a1: f64) -> f64 { crate::scalar_functions::port_image_tokens_17a88a378f02::f_gridTokens(a0, a1) }

fn f_linked_import_0(a0: f64, a1: f64) -> f64 { crate::scalar_functions::port_image_tokens_17a88a378f02::f_ceilDiv(a0, a1) }

fn f_linked_import_2(a0: f64) -> f64 { crate::scalar_functions::port_image_tokens_17a88a378f02::f_gridCells(a0) }

pub(crate) fn f_linked_expression_at_2611(p_budget: f64, p_solvedGridHeight: f64) -> f64 {
    return (f_linked_import_1((p_budget - f64::from_bits(0x4000000000000000)), p_solvedGridHeight) - f64::from_bits(0x3ff0000000000000));
}

pub(crate) fn f_linked_expression_at_3604(p_gridHeight: f64, p_gridWidth: f64, p_paddedHeight: f64, p_paddedWidth: f64) -> super::LinkedValue {
    return super::LinkedValue::Object(vec![("gridHeight", super::LinkedValue::Number(p_gridHeight)), ("gridWidth", super::LinkedValue::Number(p_gridWidth)), ("bestHeight", super::LinkedValue::Number(p_paddedHeight)), ("bestWidth", super::LinkedValue::Number(p_paddedWidth)), ("numTokens", super::LinkedValue::Number(f_linked_import_3(p_gridHeight, p_gridWidth)))]);
}

pub(crate) fn f_linked_expression_at_5829(p_width: f64, p_PATCH_SIZE: f64) -> f64 {
    return (f_linked_import_0(p_width, p_PATCH_SIZE) * p_PATCH_SIZE);
}

pub(crate) fn f_linked_expression_at_5892(p_height: f64, p_PATCH_SIZE: f64) -> f64 {
    return (f_linked_import_0(p_height, p_PATCH_SIZE) * p_PATCH_SIZE);
}

pub(crate) fn f_linked_expression_at_5939(p_paddedHeight: f64, p_paddedWidth: f64, p_MAX_IMAGE_TOKENS: f64) -> bool {
    return (f_linked_import_3(f_linked_import_2(p_paddedHeight), f_linked_import_2(p_paddedWidth)) <= p_MAX_IMAGE_TOKENS);
}

