#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_WebStartupValues {
    #[serde(rename = "openBrowser", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_openBrowser: bool,
    #[serde(rename = "host", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_host: MaybeMissing<WireText>,
    #[serde(rename = "port", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_port: MaybeMissing<WireNumber>,
    #[serde(rename = "publicUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_publicUrl: MaybeMissing<WireText>,
    #[serde(rename = "trustedHosts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_trustedHosts: Vec<WireText>,
    #[serde(rename = "tls", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tls: MaybeMissing<crate::wire_records::port_index_e0ca9a359e66::T_TlsConfig>,
});
