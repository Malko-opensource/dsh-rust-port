#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_OwnerAuthorizationRefusal, V0 => "unknown-transaction", V1 => "expired", V2 => "relay-changed", V3 => "instance-changed");
crate::named_wire_record!(N_22_T_OwnerLoginSettlement_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "identity", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_identity: crate::wire_records::port_share_api_types_47986477e47d::T_OwnerIdentityStatus,
});
crate::named_wire_record!(N_22_T_OwnerLoginSettlement_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: WireText,
});
crate::tagged_wire_union!(T_OwnerLoginSettlement, "ok", bool;
    V0(N_22_T_OwnerLoginSettlement_V0) => [true],
    V1(N_22_T_OwnerLoginSettlement_V1) => [false],
);
impl T_OwnerLoginSettlement {
    pub fn from_true(f_identity: crate::wire_records::port_share_api_types_47986477e47d::T_OwnerIdentityStatus) -> Self { Self::V0(N_22_T_OwnerLoginSettlement_V0 { f_ok: crate::wire::LiteralBool::<true>, f_identity }) }
    pub fn from_false(f_error: WireText) -> Self { Self::V1(N_22_T_OwnerLoginSettlement_V1 { f_ok: crate::wire::LiteralBool::<false>, f_error }) }
}
crate::named_wire_record!(T_OwnerAuthorizationTransaction {
    #[serde(rename = "state", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_state: WireText,
    #[serde(rename = "verifier", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_verifier: WireText,
    #[serde(rename = "challenge", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_challenge: WireText,
    #[serde(rename = "relay", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_relay: WireText,
    #[serde(rename = "instanceKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_instanceKey: WireText,
    #[serde(rename = "origin", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_origin: WireText,
    #[serde(rename = "expiresAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expiresAt: WireNumber,
});
crate::wire_choices!(N_24_N_16_T_OwnerLoginView_V0_f_status, V0 => "awaiting-code");
crate::named_wire_record!(N_16_T_OwnerLoginView_V0 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_24_N_16_T_OwnerLoginView_V0_f_status,
    #[serde(rename = "transaction", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_transaction: T_OwnerAuthorizationTransaction,
});
crate::wire_choices!(N_24_N_16_T_OwnerLoginView_V1_f_status, V0 => "redeeming");
crate::named_wire_record!(N_16_T_OwnerLoginView_V1 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_24_N_16_T_OwnerLoginView_V1_f_status,
});
crate::wire_choices!(N_24_N_16_T_OwnerLoginView_V2_f_status, V0 => "settled");
crate::named_wire_record!(N_16_T_OwnerLoginView_V2 {
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_24_N_16_T_OwnerLoginView_V2_f_status,
    #[serde(rename = "settlement", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_settlement: T_OwnerLoginSettlement,
});
crate::tagged_wire_union!(T_OwnerLoginView, "status",
    V0(N_16_T_OwnerLoginView_V0) => ["awaiting-code"],
    V1(N_16_T_OwnerLoginView_V1) => ["redeeming"],
    V2(N_16_T_OwnerLoginView_V2) => ["settled"],
);
impl T_OwnerLoginView {
    pub fn from_redeeming() -> Self { Self::V1(N_16_T_OwnerLoginView_V1 { f_status: N_24_N_16_T_OwnerLoginView_V1_f_status::V0 }) }
    pub fn from_settled(f_settlement: T_OwnerLoginSettlement) -> Self { Self::V2(N_16_T_OwnerLoginView_V2 { f_status: N_24_N_16_T_OwnerLoginView_V2_f_status::V0, f_settlement }) }
}
crate::named_wire_record!(T_CompletedOwnerAuthorization {
    #[serde(rename = "relay", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_relay: WireText,
    #[serde(rename = "instanceKey", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_instanceKey: WireText,
    #[serde(rename = "verifier", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_verifier: WireText,
});
crate::named_wire_record!(N_27_T_OwnerAuthorizationOutcome_V0 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: True,
    #[serde(rename = "completed", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_completed: T_CompletedOwnerAuthorization,
});
crate::named_wire_record!(N_27_T_OwnerAuthorizationOutcome_V1 {
    #[serde(rename = "ok", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ok: False,
    #[serde(rename = "code", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_code: T_OwnerAuthorizationRefusal,
});
crate::tagged_wire_union!(T_OwnerAuthorizationOutcome, "ok", bool;
    V0(N_27_T_OwnerAuthorizationOutcome_V0) => [true],
    V1(N_27_T_OwnerAuthorizationOutcome_V1) => [false],
);
impl T_OwnerAuthorizationOutcome {
    pub fn from_true(f_completed: T_CompletedOwnerAuthorization) -> Self { Self::V0(N_27_T_OwnerAuthorizationOutcome_V0 { f_ok: crate::wire::LiteralBool::<true>, f_completed }) }
    pub fn from_false(f_code: T_OwnerAuthorizationRefusal) -> Self { Self::V1(N_27_T_OwnerAuthorizationOutcome_V1 { f_ok: crate::wire::LiteralBool::<false>, f_code }) }
}
