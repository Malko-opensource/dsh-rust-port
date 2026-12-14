#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_WINDOWS_TRANSIENT_RENAME_ERRORS: StringTable = StringTable(&[
    (&[69,65,67,67,69,83], None),
    (&[69,66,85,83,89], None),
    (&[69,80,69,82,77], None),
]);
pub fn compare_at_7199(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[69,69,88,73,83,84], None), (&[69,80,69,82,77], None)]);
    MEMBERS.contains(key)
}
