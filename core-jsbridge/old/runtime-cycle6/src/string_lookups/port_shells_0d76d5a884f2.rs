#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_1206(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[112,119,115,104], None), (&[112,111,119,101,114,115,104,101,108,108], None)]);
    MEMBERS.contains(key)
}
