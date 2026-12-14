#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub(crate) fn f_childToolSchemasSnapshot(p_index: f64) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[116u16, 111u16, 111u16, 108u16, 45u16, 115u16, 99u16, 104u16, 101u16, 109u16, 97u16, 115u16, 46u16][..]); template_units.extend(crate::scalar_ops::number_text(p_index).encode_utf16()); template_units.extend_from_slice(&[46u16, 101u16, 120u16, 112u16, 101u16, 99u16, 116u16, 101u16, 100u16, 46u16, 106u16, 115u16, 111u16, 110u16][..]); template_units };
}

pub(crate) fn f_childSystemPromptSnapshot(p_index: f64) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[115u16, 121u16, 115u16, 116u16, 101u16, 109u16, 45u16, 112u16, 114u16, 111u16, 109u16, 112u16, 116u16, 46u16][..]); template_units.extend(crate::scalar_ops::number_text(p_index).encode_utf16()); template_units.extend_from_slice(&[46u16, 101u16, 120u16, 112u16, 101u16, 99u16, 116u16, 101u16, 100u16, 46u16, 109u16, 100u16][..]); template_units };
}

