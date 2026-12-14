#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_REGION_BEGIN: &[u16] = &[60u16, 33u16, 45u16, 45u16, 32u16, 66u16, 69u16, 71u16, 73u16, 78u16, 32u16, 71u16, 69u16, 78u16, 69u16, 82u16, 65u16, 84u16, 69u16, 68u16, 32u16, 99u16, 111u16, 114u16, 100u16, 105u16, 115u16, 45u16, 115u16, 117u16, 114u16, 102u16, 97u16, 99u16, 101u16, 32u16, 40u16, 103u16, 101u16, 110u16, 45u16, 99u16, 111u16, 114u16, 100u16, 105u16, 115u16, 45u16, 99u16, 97u16, 116u16, 97u16, 108u16, 111u16, 103u16, 46u16, 116u16, 115u16, 41u16, 32u16, 8212u16, 32u16, 100u16, 111u16, 32u16, 110u16, 111u16, 116u16, 32u16, 101u16, 100u16, 105u16, 116u16, 32u16, 98u16, 101u16, 116u16, 119u16, 101u16, 101u16, 110u16, 32u16, 109u16, 97u16, 114u16, 107u16, 101u16, 114u16, 115u16, 32u16, 45u16, 45u16, 62u16];

pub const C_REGION_END: &[u16] = &[60u16, 33u16, 45u16, 45u16, 32u16, 69u16, 78u16, 68u16, 32u16, 71u16, 69u16, 78u16, 69u16, 82u16, 65u16, 84u16, 69u16, 68u16, 32u16, 99u16, 111u16, 114u16, 100u16, 105u16, 115u16, 45u16, 115u16, 117u16, 114u16, 102u16, 97u16, 99u16, 101u16, 32u16, 45u16, 45u16, 62u16];

pub(crate) fn f_quote(p_value: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[39u16][..]); template_units.extend_from_slice((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text((crate::scalar_pattern::replace_text(p_value, &[92u16][..], &[92u16, 92u16][..], true)).as_slice(), &[39u16][..], &[92u16, 39u16][..], true)).as_slice(), &[10u16][..], &[92u16, 110u16][..], true)).as_slice()); template_units.extend_from_slice(&[39u16][..]); template_units };
}

