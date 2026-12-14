#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_23_T_DesktopPolicyIdentity_f_platform, V0 => "win32", V1 => "darwin");
crate::wire_choices!(N_23_T_DesktopPolicyIdentity_f_arch, V0 => "x64", V1 => "arm64");
crate::wire_choices!(N_23_T_DesktopPolicyIdentity_f_channel, V0 => "nightly", V1 => "stable");
crate::named_wire_record!(T_DesktopPolicyIdentity {
    #[serde(rename = "platform", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_platform: N_23_T_DesktopPolicyIdentity_f_platform,
    #[serde(rename = "bundledDshVersion", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bundledDshVersion: WireText,
    #[serde(rename = "arch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_arch: N_23_T_DesktopPolicyIdentity_f_arch,
    #[serde(rename = "channel", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_channel: N_23_T_DesktopPolicyIdentity_f_channel,
});
crate::wire_choices!(N_21_T_DesktopPolicyConfig_f_authentication, V0 => "anonymous", V1 => "feishu-test");
crate::named_wire_record!(T_DesktopPolicyConfig {
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: WireText,
    #[serde(rename = "allowedPageOrigins", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowedPageOrigins: Vec<WireText>,
    #[serde(rename = "allowedAuthOrigins", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_allowedAuthOrigins: Vec<WireText>,
    #[serde(rename = "intervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_intervalMs: WireNumber,
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "maxBackoffMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBackoffMs: WireNumber,
    #[serde(rename = "jitter", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_jitter: WireNumber,
    #[serde(rename = "authentication", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_authentication: N_21_T_DesktopPolicyConfig_f_authentication,
});
crate::wire_choices!(N_20_T_DesktopPolicyState_f_error, V0 => "unavailable", V1 => "authentication-required");
crate::named_wire_record!(T_DesktopPolicyState {
    #[serde(rename = "blocking", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_blocking: bool,
    #[serde(rename = "checking", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_checking: bool,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "detail", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_detail: MaybeMissing<WireText>,
    #[serde(rename = "page", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_page: MaybeMissing<WireText>,
    #[serde(rename = "error", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_error: MaybeMissing<N_20_T_DesktopPolicyState_f_error>,
});
