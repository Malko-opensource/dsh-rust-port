#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ViewerScope {
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "repository", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_repository: Nullable<crate::wire_records::port_types_38b7658d735e::N_36_N_18_T_ForgeViewerQuery_f_repository_present>,
    #[serde(rename = "limit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_limit: WireNumber,
});
