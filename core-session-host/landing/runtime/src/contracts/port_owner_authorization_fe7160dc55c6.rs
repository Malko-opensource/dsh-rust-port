#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OwnerAuthorizationRefusal {
    #[serde(rename = "unknown-transaction")] V_unknown_transaction,
    #[serde(rename = "expired")] V_expired,
    #[serde(rename = "relay-changed")] V_relay_changed,
    #[serde(rename = "instance-changed")] V_instance_changed,
}
impl T_OwnerAuthorizationRefusal {
    pub const ALL: &'static [Self] = &[Self::V_unknown_transaction, Self::V_expired, Self::V_relay_changed, Self::V_instance_changed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_unknown_transaction => "unknown-transaction",
            Self::V_expired => "expired",
            Self::V_relay_changed => "relay-changed",
            Self::V_instance_changed => "instance-changed",
        }
    }
}
