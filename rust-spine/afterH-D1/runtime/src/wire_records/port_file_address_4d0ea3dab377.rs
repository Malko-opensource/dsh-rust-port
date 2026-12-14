#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_21_N_13_T_FileAddress_V0_f_scope, V0 => "session");
crate::named_wire_record!(N_13_T_FileAddress_V0 {
    #[serde(rename = "scope", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scope: N_21_N_13_T_FileAddress_V0_f_scope,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::wire_choices!(N_21_N_13_T_FileAddress_V1_f_scope, V0 => "absolute");
crate::named_wire_record!(N_13_T_FileAddress_V1 {
    #[serde(rename = "scope", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scope: N_21_N_13_T_FileAddress_V1_f_scope,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::tagged_wire_union!(T_FileAddress, "scope",
    V0(N_13_T_FileAddress_V0) => ["session"],
    V1(N_13_T_FileAddress_V1) => ["absolute"],
);
impl T_FileAddress {
    pub fn from_session(f_sessionId: WireText, f_path: WireText) -> Self { Self::V0(N_13_T_FileAddress_V0 { f_scope: N_21_N_13_T_FileAddress_V0_f_scope::V0, f_sessionId, f_path }) }
    pub fn from_absolute(f_path: WireText) -> Self { Self::V1(N_13_T_FileAddress_V1 { f_scope: N_21_N_13_T_FileAddress_V1_f_scope::V0, f_path }) }
}
