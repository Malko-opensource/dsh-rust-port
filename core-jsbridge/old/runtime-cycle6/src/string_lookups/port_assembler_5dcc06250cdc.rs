#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_6720(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[116,101,120,116], None), (&[114,101,97,115,111,110,105,110,103], None)]);
    !MEMBERS.contains(key)
}
