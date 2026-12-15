#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_2858(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[97,114,109,54,52], None), (&[120,54,52], None)]);
    MEMBERS.contains(key)
}
