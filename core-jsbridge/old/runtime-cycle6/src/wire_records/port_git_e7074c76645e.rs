#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_GitRunResult {
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: Nullable<WireNumber>,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
    #[serde(rename = "truncated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_truncated: bool,
});
crate::named_wire_record!(T_GitLimits {
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "outputMaxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outputMaxBytes: WireNumber,
});
crate::named_wire_record!(T_GitWorkspace {
    #[serde(rename = "root", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_root: WireText,
    #[serde(rename = "gitDir", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_gitDir: WireText,
    #[serde(rename = "scratch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_scratch: WireText,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: crate::wire::WireMap<WireText>,
    #[serde(rename = "excludes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_excludes: Vec<WireText>,
});
crate::named_wire_record!(T_TreeBlob {
    #[serde(rename = "oid", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_oid: WireText,
    #[serde(rename = "size", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_size: WireNumber,
});
