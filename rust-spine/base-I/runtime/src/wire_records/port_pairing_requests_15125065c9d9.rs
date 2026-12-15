#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PairingLimits {
    #[serde(rename = "requestTtlMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestTtlMs: WireNumber,
    #[serde(rename = "maxRequests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxRequests: WireNumber,
    #[serde(rename = "requestIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requestIntervalMs: WireNumber,
    #[serde(rename = "pollIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pollIntervalMs: WireNumber,
});
crate::wire_choices!(N_21_N_13_T_PairingPoll_V0_f_status, V0 => "pending", V1 => "denied", V2 => "cancelled", V3 => "expired", V4 => "slow-down", V5 => "unavailable");
crate::named_wire_record!(N_13_T_PairingPoll_V0 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_21_N_13_T_PairingPoll_V0_f_status,
});
crate::wire_choices!(N_21_N_13_T_PairingPoll_V1_f_status, V0 => "completed");
crate::named_wire_record!(N_13_T_PairingPoll_V1 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_21_N_13_T_PairingPoll_V1_f_status,
    #[serde(rename = "cookie", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cookie: WireText,
});
crate::tagged_wire_union!(T_PairingPoll, "status",
    V0(N_13_T_PairingPoll_V0) => ["pending", "denied", "cancelled", "expired", "slow-down", "unavailable"],
    V1(N_13_T_PairingPoll_V1) => ["completed"],
);
impl T_PairingPoll {
    pub fn from_completed(f_cookie: WireText) -> Self { Self::V1(N_13_T_PairingPoll_V1 { f_status: N_21_N_13_T_PairingPoll_V1_f_status::V0, f_cookie }) }
}
