#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_15098(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[108,111,99,97,108,104,111,115,116], None), (&[91,58,58,49,93], None)]);
    MEMBERS.contains(key)
}
