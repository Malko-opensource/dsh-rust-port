#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WebEntryUrl {
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "open", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_open: bool,
});
crate::wire_choices!(T_WebAuthPolicy, V0 => "anonymous", V1 => "required", V2 => "deny");
crate::wire_choices!(T_WebRouteKind, V0 => "exact", V1 => "prefix");
crate::named_wire_record!(T_TlsConfig {
    #[serde(rename = "certFile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_certFile: WireText,
    #[serde(rename = "keyFile", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_keyFile: WireText,
});
crate::wire_choices!(N_8_T_Config_f_compression, V0 => "none", V1 => "gzip");
crate::named_wire_record!(T_Config {
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "port", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_port: WireNumber,
    #[serde(rename = "tls", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tls: MaybeMissing<T_TlsConfig>,
    #[serde(rename = "compression", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_compression: MaybeMissing<N_8_T_Config_f_compression>,
    #[serde(rename = "compressionLevel", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_compressionLevel: MaybeMissing<WireNumber>,
    #[serde(rename = "compressionThresholdBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_compressionThresholdBytes: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_injections_62a2ecb65605::T_IndexInjectionPlacement as T_IndexInjectionPlacement;
