#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_4847(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[69,78,79,69,78,84], None), (&[69,65,67,67,69,83], None)]);
    MEMBERS.contains(key)
}
