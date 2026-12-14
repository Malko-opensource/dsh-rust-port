#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_AgentPreset {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "order", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_order: MaybeMissing<WireNumber>,
    #[serde(rename = "broken", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_broken: MaybeMissing<WireText>,
});
