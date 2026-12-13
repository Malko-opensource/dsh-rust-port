#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_3472(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[97,110,111,110,121,109,111,117,115], None), (&[102,101,105,115,104,117,45,116,101,115,116], None)]);
    !MEMBERS.contains(key)
}
