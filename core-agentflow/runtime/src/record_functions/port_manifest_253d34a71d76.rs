#![allow(non_snake_case, unused_variables, dead_code)]
mod body_writesCurrentSessionFixtures {
#![allow(non_snake_case, non_upper_case_globals, unused_parens, unused_variables, dead_code)]

pub fn f___wire_fieldbody(p___wire_field0: &[u16], p___wire_field1: bool, p___wire_field2: bool) -> bool {
    return (((p___wire_field0 != &[114u16, 101u16, 112u16, 108u16, 97u16, 121u16][..]) && p___wire_field1) && p___wire_field2);
}


}
pub fn f_writesCurrentSessionFixtures(p_manifest: &crate::wire_records::port_manifest_253d34a71d76::T_SnapshotManifest, p_mode: &crate::contracts::port_manifest_253d34a71d76::T_SnapshotSessionWriteMode) -> bool {
    body_writesCurrentSessionFixtures::f___wire_fieldbody(&((p_mode).as_str().encode_utf16().collect::<Vec<u16>>()), (&(p_manifest).f_session).is_missing(), (&(p_manifest).f_sessionFormat).is_missing())
}
