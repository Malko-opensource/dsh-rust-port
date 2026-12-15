#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_PluginEntryId = crate::brands::port_types_f6f9bbd05c16::T_PluginEntryId;
crate::wire_choices!(N_18_T_PluginFiberPhase_present, V0 => "pending", V1 => "loading", V2 => "active", V3 => "failed", V4 => "unloading");
pub type T_PluginFiberPhase = Nullable<N_18_T_PluginFiberPhase_present>;
crate::wire_choices!(N_24_T_PresetPluginEnablement_Text, V0 => "conditional");
crate::wire_shape_union!(T_PresetPluginEnablement, Bool(bool), Text(N_24_T_PresetPluginEnablement_Text));
