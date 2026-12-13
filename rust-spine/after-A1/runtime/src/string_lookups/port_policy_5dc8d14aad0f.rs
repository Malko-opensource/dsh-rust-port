#![allow(non_upper_case_globals)]
use super::StringTable;
pub static T_SUPPORTED_PROTOCOLS: StringTable = StringTable(&[
    (&[104,116,116,112,58], None),
    (&[104,116,116,112,115,58], None),
]);
pub static T_SOCKS_PROTOCOLS: StringTable = StringTable(&[
    (&[115,111,99,107,115,58], None),
    (&[115,111,99,107,115,52,58], None),
    (&[115,111,99,107,115,52,97,58], None),
    (&[115,111,99,107,115,53,58], None),
    (&[115,111,99,107,115,53,104,58], None),
]);
pub fn compare_at_11043(key: Option<&[u16]>) -> bool {
    const MEMBERS: StringTable = StringTable(&[(&[58,58,49], None), (&[58,58], None), (&[48,46,48,46,48,46,48], None)]);
    MEMBERS.contains(key)
}
