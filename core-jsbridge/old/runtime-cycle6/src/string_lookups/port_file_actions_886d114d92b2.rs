#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_1183(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[104,116,116,112,115,58], None), (&[104,116,116,112,58], None), (&[98,108,111,98,58], None), (&[100,97,116,97,58], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_7020(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[104,116,116,112,115,58], None), (&[104,116,116,112,58], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_7218(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[108,111,99,97,108,104,111,115,116], None), (&[49,50,55,46,48,46,48,46,49], None), (&[91,58,58,49,93], None)]);
    MEMBERS.contains(key)
}
