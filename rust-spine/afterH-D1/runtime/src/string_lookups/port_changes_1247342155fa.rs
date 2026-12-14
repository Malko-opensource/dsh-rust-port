#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_4451(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[98,105,110,97,114,121], None), (&[111,118,101,114,115,105,122,101,100], None)]);
    MEMBERS.contains(key)
}
