#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_9515(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[114,101,112,108,97,99,101], None), (&[99,97,110,99,101,108], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_12464(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[114,101,112,108,97,99,101], None), (&[99,97,110,99,101,108], None)]);
    MEMBERS.contains(key)
}
pub fn compare_at_12605(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[100,101,110,105,101,100], None), (&[99,97,110,99,101,108,108,101,100], None), (&[101,120,112,105,114,101,100], None)]);
    MEMBERS.contains(key)
}
