#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

fn f_linked_import_0(a0: &[u16], a1: f64) -> Vec<u16> { crate::scalar_functions::port_index_544e5c853a7d::f_truncateWithoutSplittingSurrogatePair(a0, a1) }

pub(crate) fn f_linked_expression_at_2826(p_content: &[u16], p_maxOutputChars: f64, p_TRUNCATED_MESSAGE: &[u16]) -> Vec<u16> {
    return (if (((p_content).len() as f64) <= p_maxOutputChars) { [p_content, p_TRUNCATED_MESSAGE].concat() } else { [(f_linked_import_0(p_content, p_maxOutputChars)).as_slice(), p_TRUNCATED_MESSAGE].concat() });
}

