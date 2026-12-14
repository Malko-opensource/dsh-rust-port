#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ChildComposition {
    #[serde(rename = "agentPreset", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentPreset: MaybeMissing<WireText>,
    #[serde(rename = "persona", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_persona: MaybeMissing<WireText>,
    #[serde(rename = "toolFilter", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolFilter: MaybeMissing<crate::wire_records::port_contracts_1ec37cc93711::T_ToolRestriction>,
});
