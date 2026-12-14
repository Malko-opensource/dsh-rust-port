#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_37016(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[69,82,82,95,77,79,68,85,76,69,95,78,79,84,95,70,79,85,78,68], None), (&[69,82,82,95,80,65,67,75,65,71,69,95,80,65,84,72,95,78,79,84,95,69,88,80,79,82,84,69,68], None)]);
    MEMBERS.contains(key)
}
