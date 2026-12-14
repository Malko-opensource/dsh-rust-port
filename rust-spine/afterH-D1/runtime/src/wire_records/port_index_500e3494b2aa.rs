#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_13_T_StdioConfig_f_transport, V0 => "stdio");
crate::wire_choices!(N_13_T_StdioConfig_f_toolLoading, V0 => "eager", V1 => "on-demand");
crate::named_wire_record!(T_StdioConfig {
    #[serde(rename = "transport", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_transport: N_13_T_StdioConfig_f_transport,
    #[serde(rename = "serverName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_serverName: WireText,
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: crate::wire::WireMap<WireText>,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "toolCallTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolCallTimeoutMs: WireNumber,
    #[serde(rename = "startupTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_startupTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "closeTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_closeTimeoutMs: WireNumber,
    #[serde(rename = "expandTemplates", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expandTemplates: bool,
    #[serde(rename = "failOnStartupError", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failOnStartupError: bool,
    #[serde(rename = "maxInstructionBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxInstructionBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "reconnect", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reconnect: MaybeMissing<crate::wire_records::port_connection_dff794c9b25b::T_ReconnectConfig>,
    #[serde(rename = "toolLoading", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolLoading: N_13_T_StdioConfig_f_toolLoading,
    #[serde(rename = "catalogDescriptionMaxLength", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_catalogDescriptionMaxLength: WireNumber,
});
crate::wire_choices!(N_22_T_StreamableHttpConfig_f_transport, V0 => "streamable-http");
crate::wire_choices!(N_22_T_StreamableHttpConfig_f_toolLoading, V0 => "eager", V1 => "on-demand");
crate::named_wire_record!(T_StreamableHttpConfig {
    #[serde(rename = "oauth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_oauth: MaybeMissing<crate::wire_records::port_oauth_options_5539dedf8d42::T_McpOAuthConfig>,
    #[serde(rename = "transport", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_transport: N_22_T_StreamableHttpConfig_f_transport,
    #[serde(rename = "serverName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_serverName: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: crate::wire::WireMap<WireText>,
    #[serde(rename = "toolCallTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolCallTimeoutMs: WireNumber,
    #[serde(rename = "startupTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_startupTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "closeTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_closeTimeoutMs: WireNumber,
    #[serde(rename = "expandTemplates", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expandTemplates: bool,
    #[serde(rename = "failOnStartupError", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_failOnStartupError: bool,
    #[serde(rename = "maxInstructionBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxInstructionBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "reconnect", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reconnect: MaybeMissing<crate::wire_records::port_connection_dff794c9b25b::T_ReconnectConfig>,
    #[serde(rename = "toolLoading", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolLoading: N_22_T_StreamableHttpConfig_f_toolLoading,
    #[serde(rename = "catalogDescriptionMaxLength", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_catalogDescriptionMaxLength: WireNumber,
});
crate::tagged_wire_union!(T_Config, "transport",
    V0(T_StdioConfig) => ["stdio"],
    V1(T_StreamableHttpConfig) => ["streamable-http"],
);
pub use crate::wire_records::port_diagnostic_d283862a6d47::T_McpLocalErrorCode as T_McpLocalErrorCode;
pub use crate::wire_records::port_diagnostic_d283862a6d47::T_McpToolErrorCode as T_McpToolErrorCode;
pub use crate::wire_records::port_connection_dff794c9b25b::T_ReconnectConfig as T_ReconnectConfig;
pub use crate::wire_records::port_connection_dff794c9b25b::T_ResolvedReconnectPolicy as T_ResolvedReconnectPolicy;
pub use crate::wire_records::port_config_eaf7024a1c87::T_ConfigInput as T_ConfigInput;
pub use crate::wire_records::port_oauth_options_5539dedf8d42::T_McpOAuthConfig as T_McpOAuthConfig;
pub use crate::wire_records::port_oauth_options_5539dedf8d42::T_McpOAuthConfigInput as T_McpOAuthConfigInput;
