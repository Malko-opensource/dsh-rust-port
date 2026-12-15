#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn includes_at_676(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[105,110,115,112,101,99,116], None), (&[105,110,115,116,97,108,108], None), (&[114,101,109,111,118,101], None)]);
    MEMBERS.contains(key)
}
