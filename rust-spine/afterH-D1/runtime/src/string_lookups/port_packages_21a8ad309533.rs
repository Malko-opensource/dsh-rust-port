#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_SKIPPED_DIRECTORIES: StringTable = StringTable(&[
    (&[110,111,100,101,95,109,111,100,117,108,101,115], None),
    (&[116,101,115,116], None),
    (&[116,101,115,116,115], None),
    (&[102,105,120,116,117,114,101,115], None),
    (&[101,120,97,109,112,108,101,115], None),
    (&[101,120,97,109,112,108,101], None),
]);
pub static T_CURRENT_DSH: StringTable = StringTable(&[
    (&[119,111,114,107,115,112,97,99,101,58,42], None),
    (&[119,111,114,107,115,112,97,99,101,58,94], None),
    (&[119,111,114,107,115,112,97,99,101,58,126], None),
]);
pub fn compare_at_7880(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[], None), (&[46], None)]);
    !MEMBERS.contains(key)
}
