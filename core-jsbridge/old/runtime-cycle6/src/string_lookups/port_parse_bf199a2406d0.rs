#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_1856(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[60,60,69,79,70], None), (&[60,60,39,69,79,70,39], None), (&[60,60,34,69,79,70,34], None)]);
    MEMBERS.contains(key)
}
