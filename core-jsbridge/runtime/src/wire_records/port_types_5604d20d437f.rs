#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_CredentialRef = crate::brands::port_types_5604d20d437f::T_CredentialRef;
pub type T_CredentialKey = crate::brands::port_types_5604d20d437f::T_CredentialKey;
crate::wire_choices!(N_14_T_ApiKeyRecord_f_kind, V0 => "api-key");
crate::named_wire_record!(T_ApiKeyRecord {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_14_T_ApiKeyRecord_f_kind,
    #[serde(rename = "key", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_key: MaybeMissing<WireText>,
    #[serde(rename = "env", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_env: MaybeMissing<crate::wire::WireMap<WireText>>,
});
crate::named_wire_record!(T_CredentialInfo {
    #[serde(rename = "configured", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_configured: bool,
    #[serde(rename = "source", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_source: MaybeMissing<WireText>,
    #[serde(rename = "writable", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_writable: bool,
    #[serde(rename = "masked", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_masked: MaybeMissing<WireText>,
});
