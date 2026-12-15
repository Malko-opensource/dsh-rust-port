#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_9887(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[105,110,45,104,105,115,116,111,114,121], None), (&[97,100,100,105,116,105,111,110,45,111,110,108,121], None)]);
    MEMBERS.contains(key)
}
