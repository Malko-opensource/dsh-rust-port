#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_10063(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[112,97,114,116,105,97,108], None), (&[117,110,115,117,112,112,111,114,116,101,100], None), (&[101,114,114,111,114], None)]);
    MEMBERS.contains(key)
}
