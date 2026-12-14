#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub const C_PACKAGE_ASSET_SEGMENT: &[u16] = &[97u16, 115u16, 115u16, 101u16, 116u16, 115u16];

pub const C_PACKAGE_ASSET_EXPORT: &[u16] = &[46u16, 47u16, 97u16, 115u16, 115u16, 101u16, 116u16, 115u16, 47u16, 42u16];

pub const C_PACKAGE_ASSET_EXPORT_TARGET: &[u16] = &[46u16, 47u16, 108u16, 105u16, 98u16, 47u16, 97u16, 115u16, 115u16, 101u16, 116u16, 115u16, 47u16, 42u16];

pub const C_PACKAGE_ASSET_FILES_ENTRY: &[u16] = &[108u16, 105u16, 98u16, 47u16, 97u16, 115u16, 115u16, 101u16, 116u16, 115u16];

pub fn f_packageAssetRevisionedPath(p_assetPath: &[u16], p_rev: &[u16]) -> Vec<u16> {
    let v_dot = crate::scalar_ops::index(p_assetPath, &[46u16][..], true);
    return (if (v_dot > (crate::scalar_ops::index(p_assetPath, &[47u16][..], true) + f64::from_bits(0x3ff0000000000000))) { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice((crate::scalar_ops::slice(p_assetPath, f64::from_bits(0x0000000000000000), Some(v_dot)).to_vec()).as_slice()); template_units.extend_from_slice(&[45u16][..]); template_units.extend_from_slice(p_rev); template_units.extend_from_slice((crate::scalar_ops::slice(p_assetPath, v_dot, None).to_vec()).as_slice()); template_units } } else { { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(p_assetPath); template_units.extend_from_slice(&[45u16][..]); template_units.extend_from_slice(p_rev); template_units } });
}

