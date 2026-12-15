//! Source bindings mapped to their existing native definitions.
#![allow(non_snake_case, unused_imports)]
pub(crate) fn f_flatten(rows: &crate::data_values::Value) -> Result<crate::data_values::Value, crate::native_property_values::RowInputError> {
    crate::native_property_values::flatten_rows(rows, &[103,114,111,117,112], &[99,111,110,102,105,103])
}
