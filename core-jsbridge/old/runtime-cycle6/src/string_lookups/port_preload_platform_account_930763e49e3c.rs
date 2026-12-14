#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_671(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[101,110,95,85,83], None), (&[122,104,95,67,78], None)]);
    !MEMBERS.contains(key)
}
