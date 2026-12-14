#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_TerminalRetentionPolicy {
    #[serde(rename = "unattendedTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_unattendedTimeoutMs: WireNumber,
    #[serde(rename = "activityPollIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_activityPollIntervalMs: WireNumber,
    #[serde(rename = "cleanupRetryMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cleanupRetryMs: WireNumber,
});
