#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_PairingRequestId = crate::brands::port_pairing_types_1331f0a5e694::T_PairingRequestId;
crate::named_wire_record!(T_PairingCredential {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_PairingRequestId,
    #[serde(rename = "secret", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_secret: WireText,
});
crate::named_wire_record!(T_PendingPairingRequest {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: T_PairingRequestId,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: WireText,
    #[serde(rename = "authority", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_authority: WireText,
    #[serde(rename = "sourceIp", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sourceIp: Nullable<WireText>,
    #[serde(rename = "expiresInMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expiresInMs: WireNumber,
});
crate::wire_choices!(T_PairingDecision, V0 => "allow", V1 => "deny");
crate::wire_choices!(T_PairingDecisionResult, V0 => "approved", V1 => "denied", V2 => "unavailable");
crate::named_wire_record!(T_PairingRequestsValue {
    #[serde(rename = "requests", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_requests: Vec<T_PendingPairingRequest>,
    #[serde(rename = "pollIntervalMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pollIntervalMs: WireNumber,
});
crate::wire_choices!(T_PairingStatus, V0 => "pending", V1 => "denied", V2 => "cancelled", V3 => "expired", V4 => "slow-down", V5 => "completed", V6 => "unavailable");
