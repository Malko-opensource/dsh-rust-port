#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_5309(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[111,112,101,110], None), (&[114,101,118,101,97,108], None)]);
    !MEMBERS.contains(key)
}
pub fn compare_at_8898(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[111,112,101,110], None), (&[114,101,118,101,97,108], None)]);
    !MEMBERS.contains(key)
}
