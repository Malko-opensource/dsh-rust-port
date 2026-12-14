#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_MockIdentityPersona {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "tenantId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tenantId: MaybeMissing<WireText>,
    #[serde(rename = "displayName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_displayName: MaybeMissing<WireText>,
    #[serde(rename = "avatarUrl", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_avatarUrl: MaybeMissing<WireText>,
});
