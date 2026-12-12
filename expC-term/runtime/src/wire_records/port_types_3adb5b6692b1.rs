#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PlanProjection {
    #[serde(rename = "active", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_active: bool,
    #[serde(rename = "pending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pending: bool,
});
crate::named_wire_record!(N_30_N_15_T_PlanUnitState_f_running_present {
    #[serde(rename = "commandId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commandId: crate::brands::port_brand_dd6afa013d00::T_CommandId,
    #[serde(rename = "wanted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wanted: bool,
});
crate::named_wire_record!(T_PlanUnitState {
    #[serde(rename = "active", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_active: bool,
    #[serde(rename = "wanted", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_wanted: Nullable<bool>,
    #[serde(rename = "running", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_running: Nullable<N_30_N_15_T_PlanUnitState_f_running_present>,
    #[serde(rename = "entered", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_entered: bool,
});
