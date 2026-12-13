#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_EnvironmentLimits {
    #[serde(rename = "maxMessageBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxMessageBytes: WireNumber,
});
crate::named_wire_record!(T_EnvironmentRemoteFailure {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "code", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_code: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_EnvironmentInfo {
    #[serde(rename = "handle", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_handle: crate::brands::port_handle_48f65bc68411::T_EnvironmentHandle,
    #[serde(rename = "displayName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayName: WireText,
});
crate::named_wire_record!(T_EnvironmentExecResult {
    #[serde(rename = "exitCode", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exitCode: Nullable<WireNumber>,
    #[serde(rename = "signal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_signal: Nullable<WireText>,
    #[serde(rename = "stdout", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stdout: WireText,
    #[serde(rename = "stderr", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stderr: WireText,
});
crate::wire_choices!(T_EnvironmentAuthMechanism, V0 => "transport");
crate::wire_choices!(N_28_T_EnvironmentChannelSecurity_f_kind, V0 => "authenticated-transport");
crate::named_wire_record!(T_EnvironmentChannelSecurity {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_T_EnvironmentChannelSecurity_f_kind,
});
crate::named_wire_record!(T_EnvironmentHostKey {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: WireText,
    #[serde(rename = "fingerprint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fingerprint: WireText,
});
crate::named_wire_record!(T_EnvironmentConfirmation {
    #[serde(rename = "hostname", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hostname: WireText,
    #[serde(rename = "port", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_port: WireNumber,
    #[serde(rename = "keys", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_keys: Vec<T_EnvironmentHostKey>,
    #[serde(rename = "detail", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_detail: WireText,
});
