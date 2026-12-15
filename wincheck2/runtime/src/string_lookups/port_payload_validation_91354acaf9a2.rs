#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_21911(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[117,115,101,114], None), (&[116,111,111,108], None)]);
    MEMBERS.contains(key)
}
