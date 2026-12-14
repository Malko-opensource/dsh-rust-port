#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_2821(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[119,105,110,100,111,119,115], None), (&[109,97,99,111,115], None)]);
    MEMBERS.contains(key)
}
