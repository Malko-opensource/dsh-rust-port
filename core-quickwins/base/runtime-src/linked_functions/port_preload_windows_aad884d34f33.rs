#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_650() -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend(crate::scalar_ops::number_text({ use crate::data_values::Declaration as D; match &crate::data_modules::lookup("apps/desktop/src/windows-layout.ts").expect("generated module").1.iter().find(|(n, public, alias, _)| *n == "WINDOWS_TITLEBAR_HEIGHT" && *public && !*alias).expect("generated binding").3 { D::Number(v) => *v, _ => unreachable!("generated primitive") } }).encode_utf16()); template_units.extend_from_slice(&[112u16, 120u16][..]); template_units };
}

