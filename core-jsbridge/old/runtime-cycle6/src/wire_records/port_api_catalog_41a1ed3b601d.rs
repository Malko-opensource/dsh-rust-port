#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ApiParameter {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
});
crate::named_wire_record!(T_ServiceApiMethod {
    #[serde(rename = "signature", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signature: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "parameters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parameters: Vec<T_ApiParameter>,
    #[serde(rename = "returns", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_returns: MaybeMissing<WireText>,
    #[serde(rename = "throws", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_throws: MaybeMissing<Vec<WireText>>,
});
crate::named_wire_record!(T_ServiceApiEntry {
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
    #[serde(rename = "summary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_summary: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "methods", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_methods: Vec<T_ServiceApiMethod>,
});
crate::named_wire_record!(T_EventApiEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: WireText,
    #[serde(rename = "signature", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signature: WireText,
    #[serde(rename = "summary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_summary: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "parameters", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parameters: Vec<T_ApiParameter>,
});
crate::named_wire_record!(T_InheritedApiEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "summary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_summary: WireText,
});
crate::named_wire_record!(T_TypeApiEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "declaration", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_declaration: WireText,
});
