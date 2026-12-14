#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ForkToolRequest {
    #[serde(rename = "childSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childSessionId: WireText,
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: WireText,
    #[serde(rename = "tool", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tool: WireText,
});
crate::wire_choices!(T_ForkToolRefusal, V0 => "fork-ceiling-uninstalled", V1 => "fork-tool-not-permitted", V2 => "fork-child-mismatch", V3 => "fork-path-outside-workspace", V4 => "fork-paths-unknown");
crate::named_wire_record!(N_18_T_ForkToolDecision_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
});
crate::named_wire_record!(N_18_T_ForkToolDecision_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: T_ForkToolRefusal,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_ForkToolDecision, "ok", bool;
    V0(N_18_T_ForkToolDecision_V0) => [true],
    V1(N_18_T_ForkToolDecision_V1) => [false],
);
impl T_ForkToolDecision {
    pub fn from_true() -> Self { Self::V0(N_18_T_ForkToolDecision_V0 { f_ok: crate::wire::LiteralBool::<true> }) }
    pub fn from_false(f_code: T_ForkToolRefusal, f_message: WireText) -> Self { Self::V1(N_18_T_ForkToolDecision_V1 { f_ok: crate::wire::LiteralBool::<false>, f_code, f_message }) }
}
