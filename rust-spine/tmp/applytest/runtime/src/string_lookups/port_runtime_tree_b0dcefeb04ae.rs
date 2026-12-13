#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_2072(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[], None), (&[46], None), (&[46,46], None)]);
    MEMBERS.contains(key)
}
