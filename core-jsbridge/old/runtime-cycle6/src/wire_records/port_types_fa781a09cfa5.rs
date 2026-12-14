#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DeepSeekAuthKind, V0 => "api-key", V1 => "account");
crate::wire_choices!(T_DeepSeekAuthBilling, V0 => "auto", V1 => "api-key", V2 => "account");
crate::wire_choices!(T_DeepSeekApiKeyHeader, V0 => "authorization", V1 => "x-api-key");
crate::named_wire_record!(T_DeepSeekAuthConnection {
    #[serde(rename = "baseURL", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_baseURL: WireText,
    #[serde(rename = "reference", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reference: MaybeMissing<crate::brands::port_types_5604d20d437f::T_CredentialRef>,
    #[serde(rename = "owner", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_owner: MaybeMissing<WireText>,
});
