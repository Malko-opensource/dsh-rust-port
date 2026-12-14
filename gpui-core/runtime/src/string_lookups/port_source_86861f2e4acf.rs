#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_2833(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[112,97,116,104], None), (&[114,101,102], None)]);
    !MEMBERS.contains(key)
}
pub fn compare_at_3095(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[], None), (&[46], None), (&[46,46], None)]);
    MEMBERS.contains(key)
}
