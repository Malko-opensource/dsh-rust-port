#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_4925(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[108,105,103,104,116], None), (&[100,97,114,107], None), (&[115,121,115,116,101,109], None)]);
    MEMBERS.contains(key)
}
