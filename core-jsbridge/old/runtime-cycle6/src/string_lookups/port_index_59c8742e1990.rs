#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_56788(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[110,111,116,45,102,111,117,110,100], None), (&[110,111,45,109,97,116,99,104,105,110,103,45,118,101,114,115,105,111,110], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_56859(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[110,101,116,119,111,114,107], None), (&[116,105,109,101,111,117,116], None)]);
    MEMBERS.contains(key)
}
