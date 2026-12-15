#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

#[allow(unused_imports)]
use crate::native_predicates::{every, field, kind_in, required_field, text_is, PredicateError};
#[allow(unused_imports)]
use crate::wire_json::JsonRef;

pub(crate) fn f_linked_expression_at_1349(p_count: f64) -> bool {
    return (p_count > crate::scalar_functions::port_query_7514ffc7b652::C_SQLITE_PORTABLE_VARIABLE_LIMIT);
}

pub(crate) fn f_linked_expression_at_1430() -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[115u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16, 45u16, 115u16, 101u16, 97u16, 114u16, 99u16, 104u16, 32u16, 114u16, 101u16, 113u16, 117u16, 101u16, 115u16, 116u16, 32u16, 101u16, 120u16, 99u16, 101u16, 101u16, 100u16, 115u16, 32u16, 83u16, 81u16, 76u16, 105u16, 116u16, 101u16, 39u16, 115u16, 32u16, 112u16, 111u16, 114u16, 116u16, 97u16, 98u16, 108u16, 101u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text(crate::scalar_functions::port_query_7514ffc7b652::C_SQLITE_PORTABLE_VARIABLE_LIMIT).encode_utf16()); template_units.extend_from_slice(&[45u16, 118u16, 97u16, 114u16, 105u16, 97u16, 98u16, 108u16, 101u16, 32u16, 108u16, 105u16, 109u16, 105u16, 116u16, 59u16, 32u16, 114u16, 101u16, 100u16, 117u16, 99u16, 101u16, 32u16, 102u16, 105u16, 108u16, 116u16, 101u16, 114u16, 32u16, 118u16, 97u16, 108u16, 117u16, 101u16, 115u16][..]); template_units };
}

pub(crate) fn f_linked_expression_at_1837(p_count: f64) -> bool {
    return (p_count > crate::scalar_functions::port_query_7514ffc7b652::C_SQLITE_FTS5_OUTER_PREDICATE_LIMIT);
}

pub(crate) fn f_linked_expression_at_1921() -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[115u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16, 45u16, 115u16, 101u16, 97u16, 114u16, 99u16, 104u16, 32u16, 114u16, 101u16, 113u16, 117u16, 101u16, 115u16, 116u16, 32u16, 101u16, 120u16, 99u16, 101u16, 101u16, 100u16, 115u16, 32u16, 116u16, 104u16, 101u16, 32u16, 115u16, 117u16, 112u16, 112u16, 111u16, 114u16, 116u16, 101u16, 100u16, 32u16, 83u16, 81u16, 76u16, 105u16, 116u16, 101u16, 32u16, 70u16, 84u16, 83u16, 53u16, 32u16, 111u16, 117u16, 116u16, 101u16, 114u16, 45u16, 112u16, 114u16, 101u16, 100u16, 105u16, 99u16, 97u16, 116u16, 101u16, 32u16, 98u16, 117u16, 100u16, 103u16, 101u16, 116u16, 32u16, 111u16, 102u16, 32u16][..]); template_units.extend(crate::scalar_ops::number_text(crate::scalar_functions::port_query_7514ffc7b652::C_SQLITE_FTS5_OUTER_PREDICATE_LIMIT).encode_utf16()); template_units.extend_from_slice(&[59u16, 32u16, 114u16, 101u16, 100u16, 117u16, 99u16, 101u16, 32u16, 102u16, 105u16, 108u16, 116u16, 101u16, 114u16, 115u16][..]); template_units };
}

pub(crate) fn f_linked_array_at_13401<'a>(p_values: Option<JsonRef<'a>>) -> Result<Vec<JsonRef<'a>>, crate::linked_array_consumers::ArrayCallError> {
    let iterator = crate::linked_array_consumers::items(p_values, "filter", "values.filter")?;
    let mut result = Vec::new();
    for item in iterator { if f_linked_callable_at_13415(Some(item))? { result.push(item); } }
    Ok(result)
}

pub(crate) fn f_linked_callable_at_13415(value: Option<JsonRef<'_>>) -> Result<bool, PredicateError> {
    Ok(!(kind_in(value, 2)))
}

