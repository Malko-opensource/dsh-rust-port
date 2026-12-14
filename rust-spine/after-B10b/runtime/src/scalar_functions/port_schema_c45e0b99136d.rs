#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_STORAGE_SQLITE_SCHEMA_VERSION: f64 = f64::from_bits(0x3ff0000000000000);

pub fn f_recordTableName(p_unit: &[u16], p_table: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[117u16, 95u16][..]); template_units.extend_from_slice(p_unit); template_units.extend_from_slice(&[95u16][..]); template_units.extend_from_slice(p_table); template_units };
}

