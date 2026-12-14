#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_13_T_ReplayBlock_f_type, V0 => "text", V1 => "reasoning", V2 => "tool-call");
crate::named_wire_record!(T_ReplayBlock {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_13_T_ReplayBlock_f_type,
    #[serde(rename = "signature", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_signature: MaybeMissing<WireText>,
});
