#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_READ_LANG_BY_EXTENSION: StringTable = StringTable(&[
    (&[116,115,120], Some(&[116,115,120])),
    (&[106,115,120], Some(&[106,115,120])),
    (&[116,102], Some(&[116,102])),
    (&[116,102,118,97,114,115], Some(&[116,102,118,97,114,115])),
    (&[103,114,97,100,108,101], Some(&[103,114,97,100,108,101])),
]);
