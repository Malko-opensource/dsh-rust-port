#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_2451(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[97,117,116,104,101,110,116,105,99,97,116,105,111,110,95,101,114,114,111,114], None), (&[112,101,114,109,105,115,115,105,111,110,95,101,114,114,111,114], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_2920(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[97,112,105,95,101,114,114,111,114], None), (&[111,118,101,114,108,111,97,100,101,100,95,101,114,114,111,114], None)]);
    MEMBERS.contains(key)
}
