#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_1244(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[69,65,67,67,69,83], None), (&[69,80,69,82,77], None), (&[69,82,79,70,83], None)]);
    MEMBERS.contains(key)
}
