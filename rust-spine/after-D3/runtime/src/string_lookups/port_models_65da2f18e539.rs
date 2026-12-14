#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_2245(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[120,104,105,103,104], None), (&[109,97,120], None)]);
    MEMBERS.contains(key)
}
