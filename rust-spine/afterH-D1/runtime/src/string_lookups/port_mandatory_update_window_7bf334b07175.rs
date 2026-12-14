#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_4466(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[114,101,102,114,101,115,104], None), (&[100,111,119,110,108,111,97,100], None), (&[105,110,115,116,97,108,108], None), (&[108,97,116,101,114], None), (&[112,97,103,101], None), (&[99,111,112,121], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_4604(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[100,111,119,110,108,111,97,100], None), (&[105,110,115,116,97,108,108], None), (&[108,97,116,101,114], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_4757(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[112,97,103,101], None), (&[99,111,112,121], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_4872(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[105,110,115,116,97,108,108], None), (&[108,97,116,101,114], None)]);
    MEMBERS.contains(key)
}
