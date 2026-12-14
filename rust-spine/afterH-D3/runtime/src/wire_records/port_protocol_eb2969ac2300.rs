#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WirePosition {
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireNumber,
    #[serde(rename = "character", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_character: WireNumber,
});
crate::named_wire_record!(T_WireRange {
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: T_WirePosition,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: T_WirePosition,
});
crate::named_wire_record!(T_WireLocation {
    #[serde(rename = "uri", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uri: WireText,
    #[serde(rename = "range", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_range: T_WireRange,
});
crate::named_wire_record!(T_WireLocationLink {
    #[serde(rename = "targetUri", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetUri: WireText,
    #[serde(rename = "targetSelectionRange", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_targetSelectionRange: T_WireRange,
    #[serde(rename = "targetRange", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_targetRange: MaybeMissing<T_WireRange>,
});
crate::wire_choices!(N_19_T_WireMarkupContent_f_kind, V0 => "markdown", V1 => "plaintext");
crate::named_wire_record!(T_WireMarkupContent {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_19_T_WireMarkupContent_f_kind,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: WireText,
});
crate::named_wire_record!(T_WireMarkedStringObject {
    #[serde(rename = "language", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_language: WireText,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: WireText,
});
crate::wire_shape_union!(T_WireMarkedString, Text(WireText), Object(T_WireMarkedStringObject));
crate::wire_integer_choices!(T_WireTextDocumentSyncKind, V0 => 0, V1 => 1, V2 => 2);
crate::named_wire_record!(T_WireTextDocumentSyncOptions {
    #[serde(rename = "openClose", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_openClose: MaybeMissing<bool>,
    #[serde(rename = "change", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_change: MaybeMissing<T_WireTextDocumentSyncKind>,
});
