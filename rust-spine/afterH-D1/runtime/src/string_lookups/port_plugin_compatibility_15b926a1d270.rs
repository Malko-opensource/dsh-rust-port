#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_3220(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[119,111,114,107,115,112,97,99,101,58,94], None), (&[119,111,114,107,115,112,97,99,101,58,126], None), (&[119,111,114,107,115,112,97,99,101,58,42], None)]);
    MEMBERS.contains(key)
}
