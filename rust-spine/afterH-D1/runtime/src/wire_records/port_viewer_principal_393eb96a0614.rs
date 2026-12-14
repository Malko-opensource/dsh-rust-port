#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_22_T_ShareViewerPrincipal_f_kind, V0 => "share-viewer");
crate::named_wire_record!(N_22_T_ShareViewerPrincipal_f_actor {
    #[serde(rename = "providerId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_providerId: WireText,
    #[serde(rename = "tenantId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_tenantId: WireText,
    #[serde(rename = "subjectId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_subjectId: WireText,
    #[serde(rename = "displayName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_displayName: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ShareViewerPrincipal {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_22_T_ShareViewerPrincipal_f_kind,
    #[serde(rename = "shareId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_shareId: WireText,
    #[serde(rename = "actor", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_actor: N_22_T_ShareViewerPrincipal_f_actor,
});
