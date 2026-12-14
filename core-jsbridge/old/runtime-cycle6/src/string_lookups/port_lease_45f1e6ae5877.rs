#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_2935(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[69,65,71,65,73,78], None), (&[69,87,79,85,76,68,66,76,79,67,75], None)]);
    MEMBERS.contains(key)
}
