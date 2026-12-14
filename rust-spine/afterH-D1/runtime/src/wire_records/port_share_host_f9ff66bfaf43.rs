#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "allowedSubjectIds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowedSubjectIds: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "ownerIdentity", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerIdentity: MaybeMissing<crate::wire_records::port_types_1d6d0d1f1ae0::T_IdentityActor>,
    #[serde(rename = "ownerIdentityProvider", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerIdentityProvider: MaybeMissing<WireText>,
    #[serde(rename = "ownerIdentityTenant", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerIdentityTenant: MaybeMissing<WireText>,
    #[serde(rename = "ownerIdentitySubject", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerIdentitySubject: MaybeMissing<WireText>,
    #[serde(rename = "ownerIdentityDisplayName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerIdentityDisplayName: MaybeMissing<WireText>,
    #[serde(rename = "ownerStateFile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerStateFile: MaybeMissing<WireText>,
    #[serde(rename = "ownerCredentialFile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_ownerCredentialFile: MaybeMissing<WireText>,
});
pub use crate::wire_records::port_owner_types_f1aee7e7757e::T_OwnerShare as T_OwnerShare;
