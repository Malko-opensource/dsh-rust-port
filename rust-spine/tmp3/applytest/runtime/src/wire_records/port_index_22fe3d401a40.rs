#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_31_N_18_T_StepToolAssembly_f_tools_item {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(N_34_N_18_T_StepToolAssembly_f_sections_item {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(T_StepToolAssembly {
    #[serde(rename = "tools", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tools: Vec<N_31_N_18_T_StepToolAssembly_f_tools_item>,
    #[serde(rename = "sections", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sections: Vec<N_34_N_18_T_StepToolAssembly_f_sections_item>,
});
