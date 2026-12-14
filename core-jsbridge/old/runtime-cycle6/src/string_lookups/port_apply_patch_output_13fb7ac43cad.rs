#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_2178(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[80,65,84,67,72,95,83,89,78,84,65,88], None), (&[80,65,84,67,72,95,83,89,77,76,73,78,75,95,83,79,85,82,67,69], None)]);
    MEMBERS.contains(key)
}
