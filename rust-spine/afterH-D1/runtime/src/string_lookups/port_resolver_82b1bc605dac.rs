#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_18950(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[100,97,114,119,105,110], None), (&[119,105,110,51,50], None), (&[108,105,110,117,120], None)]);
    MEMBERS.contains(key)
}
