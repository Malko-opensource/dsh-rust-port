#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_23_T_McpManagedServerEntry_f_transport, V0 => "stdio", V1 => "streamable-http");
crate::wire_choices!(N_23_T_McpManagedServerEntry_f_toolLoading, V0 => "eager", V1 => "on-demand");
crate::named_wire_record!(T_McpManagedServerEntry {
    #[serde(rename = "oauth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_oauth: MaybeMissing<crate::wire_records::port_oauth_options_5539dedf8d42::T_McpOAuthConfigInput>,
    #[serde(rename = "transport", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_transport: N_23_T_McpManagedServerEntry_f_transport,
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
    #[serde(rename = "env", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_env: crate::wire::WireMap<WireText>,
    #[serde(rename = "cwd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cwd: WireText,
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "headers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_headers: crate::wire::WireMap<WireText>,
    #[serde(rename = "enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enabled: bool,
    #[serde(rename = "toolCallTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolCallTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "startupTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_startupTimeoutMs: WireNumber,
    #[serde(rename = "closeTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_closeTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "reconnect", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reconnect: MaybeMissing<crate::wire_records::port_connection_dff794c9b25b::T_ReconnectConfig>,
    #[serde(rename = "toolLoading", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_toolLoading: N_23_T_McpManagedServerEntry_f_toolLoading,
});
crate::wire_choices!(N_23_T_McpServerRegistration_f_transport, V0 => "stdio", V1 => "streamable-http");
crate::wire_choices!(N_23_T_McpServerRegistration_f_toolLoading, V0 => "eager", V1 => "on-demand");
crate::named_wire_record!(T_McpServerRegistration {
    #[serde(rename = "oauth", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_oauth: MaybeMissing<crate::wire_records::port_oauth_options_5539dedf8d42::T_McpOAuthConfigInput>,
    #[serde(rename = "transport", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_transport: N_23_T_McpServerRegistration_f_transport,
    #[serde(rename = "toolCallTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolCallTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "closeTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_closeTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "reconnect", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_reconnect: MaybeMissing<crate::wire_records::port_connection_dff794c9b25b::T_ReconnectConfig>,
    #[serde(rename = "command", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_command: MaybeMissing<WireText>,
    #[serde(rename = "args", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_args: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "env", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_env: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "cwd", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_cwd: MaybeMissing<WireText>,
    #[serde(rename = "url", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_url: MaybeMissing<WireText>,
    #[serde(rename = "headers", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_headers: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "startupTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_startupTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "toolLoading", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_toolLoading: MaybeMissing<N_23_T_McpServerRegistration_f_toolLoading>,
});
