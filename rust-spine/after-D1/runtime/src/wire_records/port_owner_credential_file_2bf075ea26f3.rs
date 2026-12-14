#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_StoredOwnerCredential {
    #[serde(rename = "relay", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_relay: WireText,
    #[serde(rename = "credential", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_credential: WireText,
    #[serde(rename = "expiresAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_expiresAt: MaybeMissing<WireText>,
    #[serde(rename = "displayName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_displayName: MaybeMissing<WireText>,
    #[serde(rename = "subjectId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_subjectId: MaybeMissing<WireText>,
    #[serde(rename = "avatarUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_avatarUrl: MaybeMissing<WireText>,
});
