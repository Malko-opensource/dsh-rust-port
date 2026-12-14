#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WorkspaceFileScope {
    #[serde(rename = "sessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sessionId: crate::brands::port_types_22a48cfd3f08::T_SessionId,
    #[serde(rename = "workspaceRoot", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceRoot: WireText,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
    #[serde(rename = "maxFileBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFileBytes: WireNumber,
    #[serde(rename = "maxLines", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxLines: WireNumber,
    #[serde(rename = "maxEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxEntries: WireNumber,
    #[serde(rename = "search", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_search: crate::wire_records::port_search_fb6739916f6e::T_SearchLimits,
});
