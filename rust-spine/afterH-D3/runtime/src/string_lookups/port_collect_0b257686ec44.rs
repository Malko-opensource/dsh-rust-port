#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_7354(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[46,106,115,111,110], None), (&[46,121,97,109,108], None), (&[46,121,109,108], None)]);
    MEMBERS.contains(key)
}
