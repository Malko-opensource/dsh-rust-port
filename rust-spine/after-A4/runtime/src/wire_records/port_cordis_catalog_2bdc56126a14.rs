#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_Mode, V0 => "emit", V1 => "bail", V2 => "waterfall", V3 => "parallel", V4 => "serial");
crate::named_wire_record!(T_EventEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "scope", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scope: WireText,
    #[serde(rename = "signature", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signature: WireText,
    #[serde(rename = "jsDoc", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jsDoc: WireText,
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: T_Mode,
    #[serde(rename = "doc", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_doc: WireText,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
});
crate::wire_choices!(N_20_T_ServiceMethodEntry_f_kind, V0 => "method", V1 => "property");
crate::named_wire_record!(T_ServiceMethodEntry {
    #[serde(rename = "kind", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_kind: MaybeMissing<N_20_T_ServiceMethodEntry_f_kind>,
    #[serde(rename = "signature", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signature: WireText,
    #[serde(rename = "jsDoc", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jsDoc: WireText,
});
crate::named_wire_record!(T_ServiceEntry {
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireText,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: WireText,
    #[serde(rename = "abstract", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_abstract: bool,
    #[serde(rename = "doc", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_doc: WireText,
    #[serde(rename = "methods", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_methods: Vec<T_ServiceMethodEntry>,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
});
crate::named_wire_record!(T_InheritedEntry {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "summary", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_summary: WireText,
    #[serde(rename = "source", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_source: WireText,
});
crate::named_wire_record!(T_CordisCatalogModel {
    #[serde(rename = "events", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_events: Vec<T_EventEntry>,
    #[serde(rename = "services", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_services: Vec<T_ServiceEntry>,
});
