#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_6022(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[97,103,101,110,116], None), (&[115,105,103,110,97,108], None)]);
    MEMBERS.contains(key)
}
