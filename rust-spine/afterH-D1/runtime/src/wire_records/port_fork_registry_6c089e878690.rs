#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ForkCreator {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: WireText,
    #[serde(rename = "tenantId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tenantId: WireText,
    #[serde(rename = "subjectId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subjectId: WireText,
});
crate::named_wire_record!(T_ForkRecord {
    #[serde(rename = "childSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_childSessionId: WireText,
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "sourceSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceSessionId: WireText,
    #[serde(rename = "boundary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_boundary: WireNumber,
    #[serde(rename = "creator", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_creator: T_ForkCreator,
    #[serde(rename = "createdAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_createdAt: WireText,
    #[serde(rename = "revokedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_revokedAt: MaybeMissing<WireText>,
});
crate::wire_choices!(T_ForkPromptRefusal, V0 => "fork-unknown-child", V1 => "fork-viewer-mismatch", V2 => "fork-source-revoked", V3 => "fork-ceiling-uninstalled", V4 => "fork-prepare-failed");
crate::named_wire_record!(N_20_T_ForkPromptDecision_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
});
crate::named_wire_record!(N_20_T_ForkPromptDecision_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: T_ForkPromptRefusal,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
});
crate::tagged_wire_union!(T_ForkPromptDecision, "ok", bool;
    V0(N_20_T_ForkPromptDecision_V0) => [true],
    V1(N_20_T_ForkPromptDecision_V1) => [false],
);
impl T_ForkPromptDecision {
    pub fn from_true() -> Self { Self::V0(N_20_T_ForkPromptDecision_V0 { f_ok: crate::wire::LiteralBool::<true> }) }
    pub fn from_false(f_code: T_ForkPromptRefusal, f_message: WireText) -> Self { Self::V1(N_20_T_ForkPromptDecision_V1 { f_ok: crate::wire::LiteralBool::<false>, f_code, f_message }) }
}
