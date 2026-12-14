#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "projectRootMarkers", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_projectRootMarkers: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
    #[serde(rename = "maxSourceBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxSourceBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "instructionFileCandidates", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_instructionFileCandidates: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "localInstructionFileCandidates", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_localInstructionFileCandidates: MaybeMissing<Vec<WireText>>,
});
crate::named_wire_record!(T_ResolvedDiscoveryConfig {
    #[serde(rename = "dshHome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dshHome: WireText,
    #[serde(rename = "agentsHome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentsHome: WireText,
    #[serde(rename = "projectRootMarkers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_projectRootMarkers: Vec<WireText>,
    #[serde(rename = "instructionFileCandidates", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_instructionFileCandidates: Vec<WireText>,
    #[serde(rename = "localInstructionFileCandidates", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_localInstructionFileCandidates: Vec<WireText>,
});
crate::named_wire_record!(T_ResolvedConfig {
    #[serde(rename = "dshHome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_dshHome: WireText,
    #[serde(rename = "agentsHome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_agentsHome: WireText,
    #[serde(rename = "projectRootMarkers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_projectRootMarkers: Vec<WireText>,
    #[serde(rename = "instructionFileCandidates", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_instructionFileCandidates: Vec<WireText>,
    #[serde(rename = "localInstructionFileCandidates", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_localInstructionFileCandidates: Vec<WireText>,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
    #[serde(rename = "maxSourceBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxSourceBytes: WireNumber,
});
