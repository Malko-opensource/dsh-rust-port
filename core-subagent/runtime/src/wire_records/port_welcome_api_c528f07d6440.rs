#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_19_T_WelcomeSaveResult_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
});
crate::named_wire_record!(N_19_T_WelcomeSaveResult_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
});
crate::tagged_wire_union!(T_WelcomeSaveResult, "ok", bool;
    V0(N_19_T_WelcomeSaveResult_V0) => [true],
    V1(N_19_T_WelcomeSaveResult_V1) => [false],
);
impl T_WelcomeSaveResult {
    pub fn from_true() -> Self { Self::V0(N_19_T_WelcomeSaveResult_V0 { f_ok: crate::wire::LiteralBool::<true> }) }
    pub fn from_false() -> Self { Self::V1(N_19_T_WelcomeSaveResult_V1 { f_ok: crate::wire::LiteralBool::<false> }) }
}
crate::wire_choices!(T_WelcomeNotice, V0 => "session-expired");
crate::named_wire_record!(T_WelcomeAuthentication {
    #[serde(rename = "loggedIn", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_loggedIn: bool,
    #[serde(rename = "hasApiKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasApiKey: bool,
});
