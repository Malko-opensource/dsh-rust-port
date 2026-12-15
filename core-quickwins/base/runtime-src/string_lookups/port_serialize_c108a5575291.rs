#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_8658(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[111,102,102], None), (&[108,111,119], None), (&[104,105,103,104], None), (&[109,97,120], None)]);
    MEMBERS.contains(key)
}
