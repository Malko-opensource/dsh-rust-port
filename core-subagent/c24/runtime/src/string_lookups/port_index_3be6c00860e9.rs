#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_56210(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[71,69,84], None), (&[72,69,65,68], None)]);
    !MEMBERS.contains(key)
}
