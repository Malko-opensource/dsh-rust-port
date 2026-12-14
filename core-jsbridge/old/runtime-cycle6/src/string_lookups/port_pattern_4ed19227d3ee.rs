#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_743(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[115,116,97,114,116], None), (&[101,110,100], None), (&[119,111,114,100], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_2593(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[], None), (&[117], None)]);
    !MEMBERS.contains(key)
}
