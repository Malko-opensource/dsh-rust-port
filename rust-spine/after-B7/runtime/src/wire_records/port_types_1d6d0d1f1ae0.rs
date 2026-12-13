#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_IdentityTriple {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: WireText,
    #[serde(rename = "tenantId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tenantId: WireText,
    #[serde(rename = "subjectId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subjectId: WireText,
});
crate::named_wire_record!(T_IdentityActor {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: WireText,
    #[serde(rename = "tenantId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tenantId: WireText,
    #[serde(rename = "subjectId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subjectId: WireText,
    #[serde(rename = "displayName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayName: WireText,
    #[serde(rename = "avatarUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_avatarUrl: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_IdentityAuthorizationRequest {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: WireText,
    #[serde(rename = "redirectUri", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_redirectUri: WireText,
    #[serde(rename = "scopes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scopes: Vec<WireText>,
    #[serde(rename = "loginHint", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_loginHint: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_IdentityExchangeRequest {
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireText,
    #[serde(rename = "redirectUri", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_redirectUri: WireText,
});
