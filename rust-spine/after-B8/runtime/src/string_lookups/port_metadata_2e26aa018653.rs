#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_ICON_TYPES: StringTable = StringTable(&[
    (&[46,115,118,103], Some(&[105,109,97,103,101,47,115,118,103,43,120,109,108])),
    (&[46,112,110,103], Some(&[105,109,97,103,101,47,112,110,103])),
    (&[46,106,112,103], Some(&[105,109,97,103,101,47,106,112,101,103])),
    (&[46,106,112,101,103], Some(&[105,109,97,103,101,47,106,112,101,103])),
    (&[46,119,101,98,112], Some(&[105,109,97,103,101,47,119,101,98,112])),
]);
pub fn includes_at_11355(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[104,116,116,112,115,58], None), (&[104,116,116,112,58], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_8166(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[46], None), (&[46,46], None)]);
    !MEMBERS.contains(key)
}
