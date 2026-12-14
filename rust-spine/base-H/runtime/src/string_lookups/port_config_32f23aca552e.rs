#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_20384(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[104,116,116,112,58], None), (&[104,116,116,112,115,58], None)]);
    MEMBERS.contains(key)
}
