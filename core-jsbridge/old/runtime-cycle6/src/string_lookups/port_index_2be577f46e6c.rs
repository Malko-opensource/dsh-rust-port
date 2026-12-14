#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_PLATFORMS: StringTable = StringTable(&[
    (&[119,105,110,51,50], None),
    (&[100,97,114,119,105,110], None),
    (&[108,105,110,117,120], None),
]);
pub fn includes_at_4734(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[120,54,52], None), (&[97,114,109,54,52], None)]);
    MEMBERS.contains(key)
}
