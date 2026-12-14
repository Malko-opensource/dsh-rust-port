#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_TeamState {
    #[serde(rename = "enabled", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enabled: MaybeMissing<bool>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_3a0be6fa5b73::T_TeamId,
    #[serde(rename = "tasks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tasks: Vec<crate::wire_records::port_types_3a0be6fa5b73::T_TeamTaskSnapshot>,
    #[serde(rename = "nextTaskNumber", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nextTaskNumber: WireNumber,
});
crate::named_wire_record!(T_TeamProjectionState {
    #[serde(rename = "enabled", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enabled: MaybeMissing<bool>,
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: crate::brands::port_types_3a0be6fa5b73::T_TeamId,
    #[serde(rename = "tasks", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tasks: Vec<crate::wire_records::port_types_3a0be6fa5b73::T_TeamTaskSnapshot>,
    #[serde(rename = "nextTaskNumber", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_nextTaskNumber: WireNumber,
    #[serde(rename = "inheritedEventCount", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_inheritedEventCount: WireNumber,
    #[serde(rename = "failure", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failure: MaybeMissing<WireText>,
});
