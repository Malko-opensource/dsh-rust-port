#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_3943(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[69,78,79,69,78,84], None), (&[69,78,79,84,68,73,82], None)]);
    MEMBERS.contains(key)
}
