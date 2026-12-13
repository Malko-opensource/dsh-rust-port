#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_5029(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[97,117,116,104,111,114,105,122,97,116,105,111,110], None), (&[120,45,100,115,104,45,97,117,116,104,45,116,111,107,101,110], None), (&[104,111,115,116], None), (&[99,111,110,116,101,110,116,45,108,101,110,103,116,104], None), (&[116,114,97,110,115,102,101,114,45,101,110,99,111,100,105,110,103], None), (&[99,111,110,110,101,99,116,105,111,110], None), (&[99,111,110,116,101,110,116,45,116,121,112,101], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_5382(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[108,111,99,97,108,104,111,115,116], None), (&[49,50,55,46,48,46,48,46,49], None), (&[91,58,58,49,93], None)]);
    MEMBERS.contains(key)
}
