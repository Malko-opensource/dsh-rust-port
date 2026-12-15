#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_StdioConfigInput {
    #[serde(rename = "transport", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_transport: crate::wire_records::port_index_500e3494b2aa::N_13_T_StdioConfig_f_transport,
    #[serde(rename = "serverName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_serverName: WireText,
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "maxInstructionBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxInstructionBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "reconnect", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reconnect: MaybeMissing<crate::wire_records::port_connection_dff794c9b25b::T_ReconnectConfig>,
    #[serde(rename = "args", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_args: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "env", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_env: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "toolCallTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolCallTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "startupTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_startupTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "closeTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_closeTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "expandTemplates", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expandTemplates: MaybeMissing<bool>,
    #[serde(rename = "failOnStartupError", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failOnStartupError: MaybeMissing<bool>,
    #[serde(rename = "toolLoading", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolLoading: MaybeMissing<crate::wire_records::port_index_500e3494b2aa::N_13_T_StdioConfig_f_toolLoading>,
    #[serde(rename = "catalogDescriptionMaxLength", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_catalogDescriptionMaxLength: MaybeMissing<WireNumber>,
});
crate::named_wire_record!(T_StreamableHttpConfigInput {
    #[serde(rename = "transport", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_transport: crate::wire_records::port_index_500e3494b2aa::N_22_T_StreamableHttpConfig_f_transport,
    #[serde(rename = "serverName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_serverName: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "maxInstructionBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxInstructionBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "reconnect", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reconnect: MaybeMissing<crate::wire_records::port_connection_dff794c9b25b::T_ReconnectConfig>,
    #[serde(rename = "headers", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_headers: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "toolCallTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolCallTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "startupTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_startupTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "closeTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_closeTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "expandTemplates", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expandTemplates: MaybeMissing<bool>,
    #[serde(rename = "failOnStartupError", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failOnStartupError: MaybeMissing<bool>,
    #[serde(rename = "toolLoading", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolLoading: MaybeMissing<crate::wire_records::port_index_500e3494b2aa::N_22_T_StreamableHttpConfig_f_toolLoading>,
    #[serde(rename = "catalogDescriptionMaxLength", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_catalogDescriptionMaxLength: MaybeMissing<WireNumber>,
    #[serde(rename = "oauth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_oauth: MaybeMissing<crate::wire_records::port_oauth_options_5539dedf8d42::T_McpOAuthConfigInput>,
});
crate::tagged_wire_union!(T_ConfigInput, "transport",
    V0(T_StdioConfigInput) => ["stdio"],
    V1(T_StreamableHttpConfigInput) => ["streamable-http"],
);
