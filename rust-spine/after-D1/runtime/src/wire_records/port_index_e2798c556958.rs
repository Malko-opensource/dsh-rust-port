#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_AssembledSection {
    #[serde(rename = "complete", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_complete: MaybeMissing<bool>,
    #[serde(rename = "replacement", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_replacement: MaybeMissing<WireText>,
    #[serde(rename = "retire", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_retire: MaybeMissing<bool>,
    #[serde(rename = "order", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_order: WireNumber,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "interpolate", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_interpolate: MaybeMissing<bool>,
});
crate::named_wire_record!(T_AssembledContext {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
    #[serde(rename = "interpolate", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_interpolate: MaybeMissing<bool>,
});
pub type T_PromptSectionOrderName = crate::contracts::port_index_e2798c556958::T_PromptSectionOrderName;
pub type T_PromptContextOrderName = crate::contracts::port_index_e2798c556958::T_PromptContextOrderName;
crate::named_wire_record!(T_Config {
    #[serde(rename = "includeHarnessIdentity", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_includeHarnessIdentity: MaybeMissing<bool>,
    #[serde(rename = "includeRuntimeContext", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_includeRuntimeContext: MaybeMissing<bool>,
    #[serde(rename = "personaPrefix", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_personaPrefix: MaybeMissing<WireText>,
    #[serde(rename = "personaSuffix", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_personaSuffix: MaybeMissing<WireText>,
    #[serde(rename = "toolOrder", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolOrder: MaybeMissing<Vec<WireText>>,
});
