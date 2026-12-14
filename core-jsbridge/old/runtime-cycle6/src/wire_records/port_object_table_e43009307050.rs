#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_27_T_RuntimeObjectPresentation_f_subtype, V0 => "node");
crate::named_wire_record!(T_RuntimeObjectPresentation {
    #[serde(rename = "subtype", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subtype: N_27_T_RuntimeObjectPresentation_f_subtype,
    #[serde(rename = "className", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_className: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
});
