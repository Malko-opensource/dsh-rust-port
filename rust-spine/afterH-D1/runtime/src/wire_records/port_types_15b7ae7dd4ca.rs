#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_BuiltInPresetCopyKey, V0 => "presetStandardName", V1 => "presetStandardDescription", V2 => "presetPtcName", V3 => "presetPtcDescription", V4 => "presetMinimalName", V5 => "presetMinimalDescription", V6 => "presetCordisName", V7 => "presetCordisDescription");
crate::named_wire_record!(T_PresetDisplaySource {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_PresetDisplayText {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_AgentPresetRow {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "isDefault", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_isDefault: bool,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "broken", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_broken: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_AgentPresetRoster {
    #[serde(rename = "presets", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_presets: Vec<T_AgentPresetRow>,
});
crate::named_wire_record!(T_AgentPresetDocument {
    #[serde(rename = "agentPreset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentPreset: WireText,
    #[serde(rename = "content", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_content: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
});
