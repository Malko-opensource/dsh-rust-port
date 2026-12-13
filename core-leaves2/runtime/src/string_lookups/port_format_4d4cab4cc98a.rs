#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_10048(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[47], None), (&[92], None), (&[58], None)]);
    MEMBERS.contains(key)
}
