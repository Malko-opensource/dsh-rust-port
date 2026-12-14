#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PresetSelectionConfig {
    #[serde(rename = "agentPreset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentPreset: MaybeMissing<WireText>,
    #[serde(rename = "allowedAgentPresets", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowedAgentPresets: MaybeMissing<Vec<WireText>>,
});
