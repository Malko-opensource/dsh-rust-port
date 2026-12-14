#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_13_T_ForkLineage_f_origin, V0 => "fork");
crate::named_wire_record!(T_ForkLineage {
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: N_13_T_ForkLineage_f_origin,
    #[serde(rename = "sourceSessionId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceSessionId: WireText,
    #[serde(rename = "authoredByViewer", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_authoredByViewer: bool,
    #[serde(rename = "workspaceReadOnly", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_workspaceReadOnly: bool,
});
