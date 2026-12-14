#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PushedRef {
    #[serde(rename = "remote", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_remote: WireText,
    #[serde(rename = "branch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_branch: WireText,
});
crate::named_wire_record!(T_NamedChangeRequest {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: Nullable<WireText>,
    #[serde(rename = "lookup", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_lookup: Nullable<WireText>,
    #[serde(rename = "rule", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rule: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: crate::wire_records::port_types_1a7f56606dc7::N_23_T_ForgeCommandArguments_f_kind,
});
