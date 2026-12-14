#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_1965(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[], None), (&[47], None)]);
    MEMBERS.contains(key)
}
