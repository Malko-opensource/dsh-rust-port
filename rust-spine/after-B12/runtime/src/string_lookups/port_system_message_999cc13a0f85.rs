#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_1033(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[105,109,97,103,101,47,112,110,103], None), (&[105,109,97,103,101,47,106,112,101,103], None), (&[105,109,97,103,101,47,119,101,98,112], None), (&[105,109,97,103,101,47,103,105,102], None)]);
    MEMBERS.contains(key)
}
