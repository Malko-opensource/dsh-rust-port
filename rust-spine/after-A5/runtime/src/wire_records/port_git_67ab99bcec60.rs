#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_GitConfig {
    #[serde(rename = "gitCommand", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_gitCommand: WireText,
    #[serde(rename = "gitTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_gitTimeoutMs: WireNumber,
    #[serde(rename = "graceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_graceMs: WireNumber,
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
});
crate::named_wire_record!(T_Inspection {
    #[serde(rename = "checkout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checkout: crate::wire_records::port_types_eae90564a431::T_ForgeCheckout,
    #[serde(rename = "commonDir", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commonDir: WireText,
    #[serde(rename = "upstream", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_upstream: Nullable<WireText>,
    #[serde(rename = "remotes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_remotes: Vec<crate::wire_records::port_parse_69155cc01829::T_GitRemote>,
});
crate::named_wire_record!(T_GitOutput {
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: WireNumber,
});
