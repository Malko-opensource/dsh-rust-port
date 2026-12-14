#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_AuthorizationMethod {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
});
crate::named_wire_record!(T_AuthorizationNotice {
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "url", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_url: MaybeMissing<WireText>,
    #[serde(rename = "code", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_code: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_AuthorizationPromptOption {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
crate::wire_choices!(T_AuthorizationStatus, V0 => "authorized", V1 => "cancelled");
crate::wire_choices!(T_AuthorizationSettlement, V0 => "authorized", V1 => "cancelled", V2 => "failed");
crate::named_wire_record!(T_AuthorizationOutcome {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: T_AuthorizationStatus,
});
crate::named_wire_record!(T_AuthorizationEntry {
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: crate::brands::port_types_5604d20d437f::T_CredentialKey,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "methods", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_methods: Vec<T_AuthorizationMethod>,
    #[serde(rename = "inFlight", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inFlight: bool,
});
