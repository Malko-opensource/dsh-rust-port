#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_2356(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[97,104,101,97,100], None), (&[105,100,101,110,116,105,99,97,108], None)]);
    MEMBERS.contains(key)
}
