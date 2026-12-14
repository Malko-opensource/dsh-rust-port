#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_8292(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[117,112,108,111,97,100], None), (&[112,117,114,103,101], None)]);
    !MEMBERS.contains(key)
}
