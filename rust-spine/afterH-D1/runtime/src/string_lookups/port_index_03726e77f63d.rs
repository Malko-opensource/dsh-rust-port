#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_STATIC_MISS_CODES: StringTable = StringTable(&[
    (&[69,78,79,69,78,84], None),
    (&[69,73,83,68,73,82], None),
    (&[69,78,79,84,68,73,82], None),
]);
