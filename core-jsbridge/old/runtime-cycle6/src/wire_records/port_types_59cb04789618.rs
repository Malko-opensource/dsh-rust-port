#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_LspOperation, V0 => "goToDefinition", V1 => "findReferences", V2 => "goToImplementation", V3 => "hover");
crate::named_wire_record!(T_LspPosition {
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireNumber,
    #[serde(rename = "character", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_character: WireNumber,
});
crate::named_wire_record!(T_LspRange {
    #[serde(rename = "start", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_start: T_LspPosition,
    #[serde(rename = "end", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_end: T_LspPosition,
});
crate::named_wire_record!(T_LspQueryRequest {
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: T_LspOperation,
    #[serde(rename = "filePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_filePath: WireText,
    #[serde(rename = "position", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_position: T_LspPosition,
    #[serde(rename = "workspaceRoot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceRoot: WireText,
});
crate::named_wire_record!(T_LspProviderQuery {
    #[serde(rename = "operation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operation: T_LspOperation,
    #[serde(rename = "filePath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_filePath: WireText,
    #[serde(rename = "position", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_position: T_LspPosition,
    #[serde(rename = "workspaceRoot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceRoot: WireText,
    #[serde(rename = "languageId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_languageId: WireText,
});
crate::named_wire_record!(T_LspLocation {
    #[serde(rename = "uri", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uri: WireText,
    #[serde(rename = "range", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_range: T_LspRange,
});
crate::named_wire_record!(T_LspHover {
    #[serde(rename = "contents", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_contents: WireText,
    #[serde(rename = "range", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_range: MaybeMissing<T_LspRange>,
});
crate::wire_choices!(N_24_N_16_T_LspQueryResult_V0_f_kind, V0 => "locations");
crate::named_wire_record!(N_16_T_LspQueryResult_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_LspQueryResult_V0_f_kind,
    #[serde(rename = "locations", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_locations: Vec<T_LspLocation>,
    #[serde(rename = "resolvedWorkspaceUri", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_resolvedWorkspaceUri: WireText,
});
crate::wire_choices!(N_24_N_16_T_LspQueryResult_V1_f_kind, V0 => "hover");
crate::named_wire_record!(N_16_T_LspQueryResult_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_24_N_16_T_LspQueryResult_V1_f_kind,
    #[serde(rename = "hover", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hover: Nullable<T_LspHover>,
});
crate::tagged_wire_union!(T_LspQueryResult, "kind",
    V0(N_16_T_LspQueryResult_V0) => ["locations"],
    V1(N_16_T_LspQueryResult_V1) => ["hover"],
);
impl T_LspQueryResult {
    pub fn from_locations(f_locations: Vec<T_LspLocation>, f_resolvedWorkspaceUri: WireText) -> Self { Self::V0(N_16_T_LspQueryResult_V0 { f_kind: N_24_N_16_T_LspQueryResult_V0_f_kind::V0, f_locations, f_resolvedWorkspaceUri }) }
    pub fn from_hover(f_hover: Nullable<T_LspHover>) -> Self { Self::V1(N_16_T_LspQueryResult_V1 { f_kind: N_24_N_16_T_LspQueryResult_V1_f_kind::V0, f_hover }) }
}
