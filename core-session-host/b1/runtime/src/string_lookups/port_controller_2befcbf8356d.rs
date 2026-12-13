#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_4614(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[105,110,112,117,116,45,114,101,113,117,105,114,101,100], None), (&[105,100,108,101], None)]);
    MEMBERS.contains(key)
}
