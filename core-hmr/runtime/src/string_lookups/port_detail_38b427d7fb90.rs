#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_LASTING_FAILURES: StringTable = StringTable(&[
    (&[116,111,111,45,108,97,114,103,101], None),
    (&[100,101,110,105,101,100], None),
    (&[105,110,118,97,108,105,100], None),
]);
pub fn compare_at_4554(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[46], None), (&[], None)]);
    MEMBERS.contains(key)
}
