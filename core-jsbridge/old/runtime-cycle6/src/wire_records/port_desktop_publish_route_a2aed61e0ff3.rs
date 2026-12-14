#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_21_T_DesktopPublishRoute_f_channel, V0 => "nightly", V1 => "stable");
crate::wire_choices!(N_21_T_DesktopPublishRoute_f_target, V0 => "mac-arm64", V1 => "mac-x64", V2 => "win-x64");
crate::wire_choices!(N_21_T_DesktopPublishRoute_f_preset, V0 => "test", V1 => "production");
crate::named_wire_record!(T_DesktopPublishRoute {
    #[serde(rename = "runId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runId: WireText,
    #[serde(rename = "attempt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attempt: WireText,
    #[serde(rename = "commit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commit: WireText,
    #[serde(rename = "sourceRef", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceRef: WireText,
    #[serde(rename = "channel", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_channel: N_21_T_DesktopPublishRoute_f_channel,
    #[serde(rename = "runnerName", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runnerName: WireText,
    #[serde(rename = "runnerLabel", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_runnerLabel: WireText,
    #[serde(rename = "target", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_target: N_21_T_DesktopPublishRoute_f_target,
    #[serde(rename = "preset", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_preset: N_21_T_DesktopPublishRoute_f_preset,
});
