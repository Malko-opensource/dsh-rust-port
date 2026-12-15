#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_8_T_Config_f_renderers {
    #[serde(rename = "office", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_office: Vec<crate::wire_records::port_types_62812a51278a::T_DocumentRenderer>,
    #[serde(rename = "pdf", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pdf: Vec<crate::wire_records::port_types_62812a51278a::T_DocumentRenderer>,
});
crate::named_wire_record!(N_8_T_Config_f_poppler {
    #[serde(rename = "pdftoppm", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pdftoppm: WireText,
    #[serde(rename = "pdfinfo", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pdfinfo: WireText,
});
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxConcurrentConversions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxConcurrentConversions: WireNumber,
    #[serde(rename = "maxQueuedJobs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxQueuedJobs: WireNumber,
    #[serde(rename = "maxReaders", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxReaders: WireNumber,
    #[serde(rename = "maxSourceBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxSourceBytes: WireNumber,
    #[serde(rename = "maxBackgroundConversions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBackgroundConversions: WireNumber,
    #[serde(rename = "maxCachedEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCachedEntries: WireNumber,
    #[serde(rename = "maxCachedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxCachedBytes: WireNumber,
    #[serde(rename = "maxSourceEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxSourceEntries: WireNumber,
    #[serde(rename = "outputDirectory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outputDirectory: WireText,
    #[serde(rename = "outputRetentionMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outputRetentionMs: WireNumber,
    #[serde(rename = "maxOutputStoreBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputStoreBytes: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxInputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxInputBytes: WireNumber,
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
    #[serde(rename = "maxImageResolution", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImageResolution: WireNumber,
    #[serde(rename = "maxArchiveEntries", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxArchiveEntries: WireNumber,
    #[serde(rename = "maxUncompressedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxUncompressedBytes: WireNumber,
    #[serde(rename = "fontDirectories", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fontDirectories: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "fontFallbacks", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fontFallbacks: MaybeMissing<Vec<Vec<WireText>>>,
    #[serde(rename = "maxFontFiles", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFontFiles: WireNumber,
    #[serde(rename = "maxFontFileBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxFontFileBytes: WireNumber,
    #[serde(rename = "maxLoadedFontBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxLoadedFontBytes: WireNumber,
    #[serde(rename = "renderers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_renderers: N_8_T_Config_f_renderers,
    #[serde(rename = "poppler", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_poppler: N_8_T_Config_f_poppler,
});
