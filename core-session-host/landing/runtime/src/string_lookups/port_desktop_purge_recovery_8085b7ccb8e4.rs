#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_1591(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[102,97,105,108,101,100], None), (&[116,105,109,101,111,117,116], None), (&[99,97,110,99,101,108,101,100], None)]);
    MEMBERS.contains(key)
}
#[allow(unused_imports)]
pub(crate) use self::compare_at_1591 as predicate_failed;
pub fn compare_at_3987(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[112,114,111,99,101,115,115,105,110,103], None), (&[115,117,99,99,101,115,115], None), (&[102,97,105,108,101,100], None), (&[116,105,109,101,111,117,116], None), (&[99,97,110,99,101,108,101,100], None)]);
    !MEMBERS.contains(key)
}
