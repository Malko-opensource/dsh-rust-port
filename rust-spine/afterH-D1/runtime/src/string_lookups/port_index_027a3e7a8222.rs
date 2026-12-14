#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_7130(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[105,110,115,112,101,99,116], None), (&[108,111,99,107], None), (&[117,110,108,111,99,107], None)]);
    MEMBERS.contains(key)
}
