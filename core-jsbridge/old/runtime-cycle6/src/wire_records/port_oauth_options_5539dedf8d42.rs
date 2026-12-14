#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_McpOAuthConfig {
    #[serde(rename = "credentialKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_credentialKey: WireText,
    #[serde(rename = "clientId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_clientId: MaybeMissing<WireText>,
    #[serde(rename = "scope", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_scope: MaybeMissing<WireText>,
    #[serde(rename = "requestTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestTimeoutMs: WireNumber,
    #[serde(rename = "authorizationTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_authorizationTimeoutMs: WireNumber,
});
crate::named_wire_record!(T_McpOAuthConfigInput {
    #[serde(rename = "credentialKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_credentialKey: WireText,
    #[serde(rename = "clientId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_clientId: MaybeMissing<WireText>,
    #[serde(rename = "scope", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_scope: MaybeMissing<WireText>,
    #[serde(rename = "requestTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "authorizationTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_authorizationTimeoutMs: MaybeMissing<WireNumber>,
});
