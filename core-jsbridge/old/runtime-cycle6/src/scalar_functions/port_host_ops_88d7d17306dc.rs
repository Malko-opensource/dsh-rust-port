#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f_modToolName(p_plugin: &[u16], p_tool: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[109u16, 99u16, 112u16, 95u16, 95u16][..]); template_units.extend_from_slice(p_plugin); template_units.extend_from_slice(&[95u16, 95u16][..]); template_units.extend_from_slice(p_tool); template_units };
}

