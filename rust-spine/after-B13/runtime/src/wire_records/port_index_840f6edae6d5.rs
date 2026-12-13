#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "handle", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_handle: MaybeMissing<WireText>,
    #[serde(rename = "displayName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_displayName: MaybeMissing<WireText>,
    #[serde(rename = "configFile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_configFile: MaybeMissing<WireText>,
    #[serde(rename = "host", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_host: WireText,
    #[serde(rename = "daemonPath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_daemonPath: MaybeMissing<WireText>,
    #[serde(rename = "node", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_node: WireText,
    #[serde(rename = "hostKeys", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hostKeys: Vec<WireText>,
    #[serde(rename = "knownHostsFile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_knownHostsFile: MaybeMissing<WireText>,
    #[serde(rename = "ssh", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ssh: Vec<WireText>,
    #[serde(rename = "sshKeygen", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sshKeygen: Vec<WireText>,
    #[serde(rename = "killGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_killGraceMs: WireNumber,
    #[serde(rename = "maxOutputBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxOutputBytes: WireNumber,
});
