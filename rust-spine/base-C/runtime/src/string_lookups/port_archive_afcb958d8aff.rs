#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_UNREADABLE_ATTACHMENT_CODES: StringTable = StringTable(&[
    (&[65,84,84,65,67,72,77,69,78,84,95,78,79,84,95,70,79,85,78,68], None),
    (&[73,78,86,65,76,73,68,95,65,84,84,65,67,72,77,69,78,84,95,82,69,70], None),
]);
pub fn compare_at_8622(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[46], None), (&[46,46], None), (&[], None)]);
    MEMBERS.contains(key)
}
