#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_RESERVED_PATH_SEGMENTS: StringTable = StringTable(&[
    (&[], None),
    (&[46], None),
    (&[46,46], None),
]);
