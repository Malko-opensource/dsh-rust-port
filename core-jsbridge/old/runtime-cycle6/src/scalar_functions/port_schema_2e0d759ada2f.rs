#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_SESSION_QUERY_SQLITE_SCHEMA_VERSION: f64 = f64::from_bits(0x4020000000000000);

pub const C_SESSION_QUERY_SQLITE_APPLICATION_ID: f64 = f64::from_bits(0x41d114d214400000);

pub(crate) fn f_quoteIdentifier(p_value: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[34u16][..]); template_units.extend_from_slice((crate::scalar_pattern::replace_text(p_value, &[34u16][..], &[34u16, 34u16][..], true)).as_slice()); template_units.extend_from_slice(&[34u16][..]); template_units };
}

