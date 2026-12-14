#![allow(non_snake_case, unused_variables, dead_code)]
mod body_desktopCorePackageSpec {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

const C_DESKTOP_PACKAGES_DIR: &[u16] = &[100u16, 101u16, 115u16, 107u16, 116u16, 111u16, 112u16, 45u16, 112u16, 97u16, 99u16, 107u16, 97u16, 103u16, 101u16, 115u16];

pub fn f___wire_fieldbody(p___wire_field0: &[u16]) -> Vec<u16> {
    return { let mut template_units = Vec::<u16>::new(); template_units.extend_from_slice(&[102u16, 105u16, 108u16, 101u16, 58u16, 46u16, 47u16][..]); template_units.extend_from_slice(C_DESKTOP_PACKAGES_DIR); template_units.extend_from_slice(&[47u16][..]); template_units.extend_from_slice(p___wire_field0); template_units };
}


}
pub fn f_desktopCorePackageSpec(p_record: &crate::wire_records::port_core_package_set_b2fd8975a431::T_DesktopCorePackageRecord) -> Vec<u16> {
    body_desktopCorePackageSpec::f___wire_fieldbody((&(p_record).f_file).0.as_slice())
}
