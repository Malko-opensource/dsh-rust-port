#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_AllowedModelRoute {
    #[serde(rename = "provider", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_provider: WireText,
    #[serde(rename = "model", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_model: WireText,
});
crate::named_wire_record!(T_ModelSelectionPolicy {
    #[serde(rename = "routes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_routes: Vec<T_AllowedModelRoute>,
});
crate::named_wire_record!(T_DelegationModelRequest {
    #[serde(rename = "provider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_provider: MaybeMissing<WireText>,
    #[serde(rename = "model", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_model: MaybeMissing<WireText>,
    #[serde(rename = "reasoning_effort", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reasoning_effort: MaybeMissing<WireText>,
});
