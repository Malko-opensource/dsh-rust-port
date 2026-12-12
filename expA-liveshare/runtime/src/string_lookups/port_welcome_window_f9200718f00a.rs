#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_1069(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[100,97,114,119,105,110], None), (&[119,105,110,51,50], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_3942(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[97,117,116,104,95,112,97,103,101,95,118,105,101,119], None), (&[97,112,105,95,107,101,121,95,115,97,118,101,95,99,108,105,99,107], None)]);
    MEMBERS.contains(key)
}
