#![allow(non_snake_case, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_linked_expression_at_1383() -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[112u16, 111u16, 115u16, 105u16, 116u16, 105u16, 111u16, 110u16, 58u16, 102u16, 105u16, 120u16, 101u16, 100u16, 59u16, 116u16, 111u16, 112u16, 58u16][..]); template_units.extend(crate::scalar_ops::number_text({ use crate::data_values::Declaration as D; match &crate::data_modules::lookup("apps/desktop/src/windows-layout.ts").expect("generated module").1.iter().find(|(n, public, alias, _)| *n == "WINDOWS_TITLEBAR_HEIGHT" && *public && !*alias).expect("generated binding").3 { D::Number(v) => *v, _ => unreachable!("generated primitive") } }).encode_utf16()); template_units.extend_from_slice(&[112u16, 120u16, 59u16, 108u16, 101u16, 102u16, 116u16, 58u16, 48u16, 59u16, 114u16, 105u16, 103u16, 104u16, 116u16, 58u16, 48u16, 59u16, 98u16, 111u16, 116u16, 116u16, 111u16, 109u16, 58u16, 48u16, 59u16, 122u16, 45u16, 105u16, 110u16, 100u16, 101u16, 120u16, 58u16, 50u16, 49u16, 52u16, 55u16, 52u16, 56u16, 51u16, 54u16, 52u16, 55u16][..]); template_units };
}

