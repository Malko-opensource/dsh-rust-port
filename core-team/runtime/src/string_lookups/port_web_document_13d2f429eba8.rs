#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_923(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[71,69,84], None), (&[72,69,65,68], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_1593(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[47], None), (&[47,105,110,100,101,120,46,104,116,109,108], None)]);
    MEMBERS.contains(key)
}
