#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_26_T_CompositionRowEnablement_Text, V0 => "conditional");
crate::wire_shape_union!(T_CompositionRowEnablement, Bool(bool), Text(N_26_T_CompositionRowEnablement_Text));
crate::named_wire_record!(N_38_N_23_T_AgentPresetInspection_f_modules_item {
    #[serde(rename = "moduleName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_moduleName: WireText,
    #[serde(rename = "baseUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_baseUrl: MaybeMissing<WireText>,
    #[serde(rename = "useHostBase", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_useHostBase: bool,
});
crate::named_wire_record!(T_AgentPresetInspection {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "modules", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_modules: Vec<N_38_N_23_T_AgentPresetInspection_f_modules_item>,
    #[serde(rename = "leakedServices", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_leakedServices: Vec<WireText>,
});
