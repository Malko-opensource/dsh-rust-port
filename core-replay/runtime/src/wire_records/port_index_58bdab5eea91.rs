#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_28_N_20_T_McpResourceRequest_V0_f_method, V0 => "resources/list", V1 => "resources/templates/list");
crate::named_wire_record!(N_20_T_McpResourceRequest_V0 {
    #[serde(rename = "method", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_method: N_28_N_20_T_McpResourceRequest_V0_f_method,
    #[serde(rename = "cursor", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cursor: MaybeMissing<WireText>,
});
crate::wire_choices!(N_28_N_20_T_McpResourceRequest_V1_f_method, V0 => "resources/read");
crate::named_wire_record!(N_20_T_McpResourceRequest_V1 {
    #[serde(rename = "method", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_method: N_28_N_20_T_McpResourceRequest_V1_f_method,
    #[serde(rename = "uri", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_uri: WireText,
});
crate::tagged_wire_union!(T_McpResourceRequest, "method",
    V0(N_20_T_McpResourceRequest_V0) => ["resources/list", "resources/templates/list"],
    V1(N_20_T_McpResourceRequest_V1) => ["resources/read"],
);
