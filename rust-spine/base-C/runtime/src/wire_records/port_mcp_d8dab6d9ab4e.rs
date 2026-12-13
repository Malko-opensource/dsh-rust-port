#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_24_T_BrowserMcpLaunchConfig_f_mode, V0 => "launch");
crate::named_wire_record!(T_BrowserMcpLaunchConfig {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_24_T_BrowserMcpLaunchConfig_f_mode,
    #[serde(rename = "headless", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headless: bool,
    #[serde(rename = "executablePath", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_executablePath: MaybeMissing<WireText>,
    #[serde(rename = "toolCallTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolCallTimeoutMs: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_24_T_BrowserMcpAttachConfig_f_mode, V0 => "attach");
crate::named_wire_record!(T_BrowserMcpAttachConfig {
    #[serde(rename = "mode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mode: N_24_T_BrowserMcpAttachConfig_f_mode,
    #[serde(rename = "endpoint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_endpoint: WireText,
    #[serde(rename = "toolCallTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolCallTimeoutMs: MaybeMissing<WireNumber>,
});
crate::tagged_wire_union!(T_BrowserMcpConfig, "mode",
    V0(T_BrowserMcpLaunchConfig) => ["launch"],
    V1(T_BrowserMcpAttachConfig) => ["attach"],
);
crate::named_wire_record!(T_SessionMcpOptions {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "exclusive", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exclusive: bool,
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
    #[serde(rename = "env", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_env: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "toolCallTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolCallTimeoutMs: MaybeMissing<WireNumber>,
});
