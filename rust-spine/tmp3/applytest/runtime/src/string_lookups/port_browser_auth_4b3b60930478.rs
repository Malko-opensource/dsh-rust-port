#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_8281(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[118,49], None), (&[118,50], None)]);
    !MEMBERS.contains(key)
}
pub fn compare_at_16071(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[97,110,115,119,101,114], None), (&[110,111,110,101], None)]);
    !MEMBERS.contains(key)
}
