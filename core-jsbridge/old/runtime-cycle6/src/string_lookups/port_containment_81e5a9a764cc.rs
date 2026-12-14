#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_MISSING_CODES: StringTable = StringTable(&[
    (&[69,78,79,69,78,84], None),
    (&[69,78,79,84,68,73,82], None),
]);
