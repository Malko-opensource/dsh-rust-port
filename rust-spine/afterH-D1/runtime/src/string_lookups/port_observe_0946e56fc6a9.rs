#![allow(non_upper_case_globals)]
use super::StringTable;
pub fn compare_at_870(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[114,117,110,110,105,110,103], None), (&[115,116,111,112,112,105,110,103], None)]);
    !MEMBERS.contains(key)
}
#[allow(unused_imports)]
pub(crate) use self::compare_at_870 as predicate_isTerminal;
