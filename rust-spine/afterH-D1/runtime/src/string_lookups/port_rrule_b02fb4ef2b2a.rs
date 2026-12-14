#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_12638(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[77,73,78,85,84,69,76,89], None), (&[72,79,85,82,76,89], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_17080(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[77,73,78,85,84,69,76,89], None), (&[72,79,85,82,76,89], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_17659(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[77,79,78,84,72,76,89], None), (&[89,69,65,82,76,89], None)]);
    MEMBERS.contains(key)
}
