#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_2660(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[69,78,79,69,78,84], None), (&[69,78,79,84,68,73,82], None), (&[69,73,83,68,73,82], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_7720(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[46,121,109,108], None), (&[46,121,97,109,108], None), (&[46,106,115,111,110], None)]);
    MEMBERS.contains(key)
}
