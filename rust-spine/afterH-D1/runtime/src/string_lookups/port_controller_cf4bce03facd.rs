#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_4549(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[83,69,83,83,73,79,78,95,81,85,69,82,89,95,83,69,83,83,73,79,78,95,78,79,84,95,70,79,85,78,68], None), (&[115,101,115,115,105,111,110,47,110,111,116,45,102,111,117,110,100], None)]);
    MEMBERS.contains(key)
}
