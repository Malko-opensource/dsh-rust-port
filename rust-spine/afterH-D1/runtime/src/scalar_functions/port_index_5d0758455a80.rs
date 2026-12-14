#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_name: &[u16] = &[116u16, 111u16, 111u16, 108u16, 45u16, 115u16, 107u16, 105u16, 108u16, 108u16];

fn pattern_0() -> &'static crate::scalar_pattern::Pattern {
    static COMPILED: std::sync::OnceLock<crate::scalar_pattern::Pattern> = std::sync::OnceLock::new();
    COMPILED.get_or_init(|| crate::scalar_pattern::Pattern::new(r"[\x01\x03\x05\x07\x09\x0b\x0d\x0f\x11\x13]+", &[0, 9, 14, 32, 33, 160, 161, 5760, 5761, 8192, 8203, 8232, 8234, 8239, 8240, 8287, 8288, 12288, 12289, 65279, 65280], false))
}

pub(crate) fn f_incompleteCatalogNotice() -> Vec<u16> {
    return (&[83u16, 111u16, 109u16, 101u16, 32u16, 115u16, 107u16, 105u16, 108u16, 108u16, 115u16, 32u16, 99u16, 111u16, 117u16, 108u16, 100u16, 32u16, 110u16, 111u16, 116u16, 32u16, 98u16, 101u16, 32u16, 99u16, 104u16, 101u16, 99u16, 107u16, 101u16, 100u16, 46u16, 32u16, 79u16, 110u16, 108u16, 121u16, 32u16, 99u16, 111u16, 110u16, 102u16, 105u16, 114u16, 109u16, 101u16, 100u16, 32u16, 115u16, 107u16, 105u16, 108u16, 108u16, 115u16, 32u16, 97u16, 114u16, 101u16, 32u16, 108u16, 105u16, 115u16, 116u16, 101u16, 100u16, 59u16, 32u16, 97u16, 32u16, 108u16, 111u16, 119u16, 101u16, 114u16, 45u16, 112u16, 114u16, 105u16, 111u16, 114u16, 105u16, 116u16, 121u16, 32u16, 100u16, 101u16, 102u16, 105u16, 110u16, 105u16, 116u16, 105u16, 111u16, 110u16, 32u16, 111u16, 102u16, 32u16, 116u16, 104u16, 101u16, 32u16, 115u16, 97u16, 109u16, 101u16, 32u16, 110u16, 97u16, 109u16, 101u16, 32u16, 109u16, 97u16, 121u16, 32u16, 98u16, 101u16, 32u16, 115u16, 101u16, 108u16, 101u16, 99u16, 116u16, 101u16, 100u16, 32u16, 119u16, 104u16, 101u16, 110u16, 32u16, 97u16, 32u16, 112u16, 114u16, 101u16, 102u16, 101u16, 114u16, 114u16, 101u16, 100u16, 32u16, 115u16, 111u16, 117u16, 114u16, 99u16, 101u16, 32u16, 105u16, 115u16, 32u16, 117u16, 110u16, 97u16, 118u16, 97u16, 105u16, 108u16, 97u16, 98u16, 108u16, 101u16, 46u16, 32u16, 68u16, 105u16, 115u16, 99u16, 111u16, 118u16, 101u16, 114u16, 121u16, 32u16, 119u16, 105u16, 108u16, 108u16, 32u16, 98u16, 101u16, 32u16, 114u16, 101u16, 116u16, 114u16, 105u16, 101u16, 100u16, 32u16, 111u16, 110u16, 32u16, 116u16, 104u16, 101u16, 32u16, 110u16, 101u16, 120u16, 116u16, 32u16, 114u16, 101u16, 113u16, 117u16, 101u16, 115u16, 116u16, 46u16][..]).to_vec();
}

pub(crate) fn f_catalogDescription(p_value: &[u16], p_maxLength: f64) -> Vec<u16> {
    let v_normalized = crate::scalar_ops::trim((pattern_0().replace(p_value, &[32u16][..], true)).as_slice()).to_vec();
    return (if (((v_normalized.as_slice()).len() as f64) <= p_maxLength) { (v_normalized.as_slice()).to_vec() } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(v_normalized.as_slice(), f64::from_bits(0x0000000000000000), Some((p_maxLength - f64::from_bits(0x4008000000000000)))).to_vec()).as_slice()); template_units.extend_from_slice(&[46u16, 46u16, 46u16][..]); template_units } });
}

