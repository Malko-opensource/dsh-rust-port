#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_2322(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[32], None), (&[10], None), (&[13], None), (&[9], None)]);
    MEMBERS.contains(key)
}
#[allow(unused_imports)]
pub(crate) use self::compare_at_2322 as predicate_isWhitespace;
pub fn compare_at_23088(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[125], None), (&[44], None), (&[58], None), (&[93], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_23258(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[123], None), (&[91], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_23533(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[44], None), (&[125], None)]);
    !MEMBERS.contains(key)
}
pub fn compare_at_23898(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[123], None), (&[91], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_23987(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[125], None), (&[93], None)]);
    MEMBERS.contains(key)
}
