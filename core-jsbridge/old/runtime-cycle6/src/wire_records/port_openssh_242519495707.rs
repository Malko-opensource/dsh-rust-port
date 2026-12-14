#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_SshDestination {
    #[serde(rename = "hostname", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hostname: WireText,
    #[serde(rename = "port", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_port: WireText,
    #[serde(rename = "knownHostsName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_knownHostsName: WireText,
    #[serde(rename = "userKnownHostsFiles", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_userKnownHostsFiles: Vec<WireText>,
    #[serde(rename = "globalKnownHostsFiles", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_globalKnownHostsFiles: Vec<WireText>,
});
crate::named_wire_record!(T_SshCommandResult {
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: Nullable<WireNumber>,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
});
pub type T_ToolArgv = crate::wire::NonEmpty<WireText>;
crate::named_wire_record!(T_ScannedKey {
    #[serde(rename = "line", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_line: WireText,
    #[serde(rename = "fingerprint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fingerprint: WireText,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: WireText,
});
crate::named_wire_record!(T_RemoteDaemon {
    #[serde(rename = "node", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_node: WireText,
    #[serde(rename = "daemonPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_daemonPath: WireText,
    #[serde(rename = "digest", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_digest: WireText,
});
