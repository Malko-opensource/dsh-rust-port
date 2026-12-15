#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_5694(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[115,116,111,112], None), (&[108,101,110,103,116,104], None), (&[116,111,111,108,85,115,101], None), (&[101,114,114,111,114], None), (&[97,98,111,114,116,101,100], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_6814(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[116,101,120,116], None), (&[114,101,97,115,111,110,105,110,103], None), (&[116,111,111,108,45,99,97,108,108], None)]);
    MEMBERS.contains(key)
}
