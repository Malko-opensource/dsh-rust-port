#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_1049(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[92], None), (&[47], None)]);
    MEMBERS.contains(key)
}
