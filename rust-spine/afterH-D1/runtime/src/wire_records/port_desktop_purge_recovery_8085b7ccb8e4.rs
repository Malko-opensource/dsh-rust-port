#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_20_T_DesktopPurgeRecord_f_status, V0 => "pending", V1 => "processing", V2 => "success", V3 => "failed", V4 => "timeout", V5 => "canceled", V6 => "unknown");
crate::named_wire_record!(T_DesktopPurgeRecord {
    #[serde(rename = "zoneId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_zoneId: WireText,
    #[serde(rename = "publicUrl", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_publicUrl: WireText,
    #[serde(rename = "submittedAt", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_submittedAt: WireText,
    #[serde(rename = "jobId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_jobId: MaybeMissing<WireText>,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: N_20_T_DesktopPurgeRecord_f_status,
    #[serde(rename = "observedAt", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_observedAt: MaybeMissing<WireText>,
    #[serde(rename = "diagnostic", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_diagnostic: MaybeMissing<WireText>,
});
