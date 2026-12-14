#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_23836(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[100,111,99], None), (&[100,111,99,120], None), (&[120,108,115], None), (&[120,108,115,120], None), (&[112,112,116], None), (&[112,112,116,120], None)]);
    !MEMBERS.contains(key)
}
pub fn compare_at_35706(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[], None), (&[46,46], None)]);
    MEMBERS.contains(key)
}
