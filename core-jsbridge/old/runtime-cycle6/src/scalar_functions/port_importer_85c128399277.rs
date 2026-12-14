#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_conversationEntry(p_id: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[99u16, 104u16, 97u16, 116u16, 95u16, 115u16, 101u16, 115u16, 115u16, 105u16, 111u16, 110u16, 115u16, 47u16][..]); template_units.extend_from_slice(p_id); template_units.extend_from_slice(&[46u16, 106u16, 115u16, 111u16, 110u16][..]); template_units };
}

