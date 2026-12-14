#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_15_T_PendingModule_f_reason, V0 => "host-module", V1 => "unmanaged-plugin", V2 => "module-comparison");
crate::named_wire_record!(T_PendingModule {
    #[serde(rename = "url", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_url: WireText,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: N_15_T_PendingModule_f_reason,
});
crate::wire_choices!(N_23_T_ProfileReconciliation_f_restartReason, V0 => "module-comparison", V1 => "package-moved");
crate::named_wire_record!(T_ProfileReconciliation {
    #[serde(rename = "warnings", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_warnings: Vec<WireText>,
    #[serde(rename = "pending", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pending: Vec<T_PendingModule>,
    #[serde(rename = "restartReason", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_restartReason: MaybeMissing<N_23_T_ProfileReconciliation_f_restartReason>,
});
