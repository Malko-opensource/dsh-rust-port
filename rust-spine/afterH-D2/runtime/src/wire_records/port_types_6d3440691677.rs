#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_RemoteConnectionUnavailable, V0 => "unreachable-host", V1 => "untrusted-host");
crate::wire_choices!(T_RemoteLoginState, V0 => "none", V1 => "pending", V2 => "used", V3 => "expired", V4 => "cancelled", V5 => "replaced");
crate::wire_choices!(N_24_T_RemoteConnectionStatus_f_availability, V0 => "available", V1 => "unreachable-host", V2 => "untrusted-host");
crate::named_wire_record!(T_RemoteConnectionStatus {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "availability", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_availability: N_24_T_RemoteConnectionStatus_f_availability,
    #[serde(rename = "loginUrlAllowed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_loginUrlAllowed: bool,
    #[serde(rename = "ticket", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ticket: T_RemoteLoginState,
    #[serde(rename = "pollIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pollIntervalMs: WireNumber,
});
