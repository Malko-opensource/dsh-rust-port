#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_BROWSER_DOCUMENTS: StringTable = StringTable(&[
    (&[46,104,116,109,108], None),
    (&[46,104,116,109], None),
    (&[46,120,104,116,109,108], None),
    (&[46,115,118,103], None),
]);
pub fn compare_at_9132(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[100,97,114,119,105,110], None), (&[119,105,110,51,50], None)]);
    MEMBERS.contains(key)
}
