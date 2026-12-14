#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_14289(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[104,116,116,112,58], None), (&[104,116,116,112,115,58], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_17825(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[104,116,116,112,58], None), (&[104,116,116,112,115,58], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_42152(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[47,102,97,118,105,99,111,110,46,115,118,103], None), (&[47,109,97,110,105,102,101,115,116,46,119,101,98,109,97,110,105,102,101,115,116], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_83262(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[119,105,110,51,50], None), (&[100,97,114,119,105,110], None)]);
    MEMBERS.contains(key)
}
pub fn includes_at_83313(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[120,54,52], None), (&[97,114,109,54,52], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_45753(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[117,115,97,103,101], None), (&[116,111,112,45,117,112], None)]);
    !MEMBERS.contains(key)
}
pub fn compare_at_46535(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[108,105,103,104,116], None), (&[100,97,114,107], None), (&[115,121,115,116,101,109], None)]);
    !MEMBERS.contains(key)
}
pub fn compare_at_68260(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[97,112,112,108,105,99,97,116,105,111,110], None), (&[101,100,105,116], None)]);
    !MEMBERS.contains(key)
}
pub fn compare_at_79837(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[100,115,104,58,47,47,111,112,101,110], None), (&[100,115,104,58,47,47,111,112,101,110,47], None)]);
    MEMBERS.contains(key)
}
