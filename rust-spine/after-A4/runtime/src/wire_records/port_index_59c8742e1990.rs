#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "pnpmCommand", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pnpmCommand: MaybeMissing<WireText>,
    #[serde(rename = "outputBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_outputBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "lockWaitMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_lockWaitMs: MaybeMissing<WireNumber>,
    #[serde(rename = "inspectTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_inspectTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "githubConnectionTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_githubConnectionTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "gitTransportTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_gitTransportTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "idleTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_idleTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "registry", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_registry: MaybeMissing<WireText>,
    #[serde(rename = "fallbackRegistries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fallbackRegistries: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "versionListLimit", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_versionListLimit: MaybeMissing<WireNumber>,
    #[serde(rename = "versionLookupConcurrency", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_versionLookupConcurrency: MaybeMissing<WireNumber>,
    #[serde(rename = "detailMaxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detailMaxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "detailImageMaxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detailImageMaxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "detailFetchTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detailFetchTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "detailNpmFileSources", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detailNpmFileSources: MaybeMissing<Vec<crate::wire_records::port_types_5f2a772aae2a::T_NpmFileSource>>,
});
pub use crate::wire_records::port_error_2152d335995f::T_PluginManagerErrorCode as T_PluginManagerErrorCode;
pub use crate::wire_records::port_install_spec_b09c20d57686::T_ParsedInstallSpec as T_ParsedInstallSpec;
