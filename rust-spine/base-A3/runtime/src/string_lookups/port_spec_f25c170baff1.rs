#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_6015(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[115,105,110,103,108,101], None), (&[112,101,114,45,114,101,99,111,114,100], None)]);
    !MEMBERS.contains(key)
}
