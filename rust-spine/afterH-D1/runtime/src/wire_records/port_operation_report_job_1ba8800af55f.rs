#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_OperationReportJobInput {
    #[serde(rename = "reportPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reportPath: WireText,
    #[serde(rename = "directory", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_directory: WireText,
    #[serde(rename = "limits", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_limits: crate::wire_records::port_operation_report_2688f85a1d96::T_OperationReportLimits,
    #[serde(rename = "journal", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_journal: Nullable<crate::wire_records::port_operation_journal_e72cab1c8b85::T_OperationJournalStatus>,
});
crate::named_wire_record!(T_OperationReportJobOptions {
    #[serde(rename = "timeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timeoutMs: WireNumber,
    #[serde(rename = "cancellationGraceMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cancellationGraceMs: WireNumber,
});
crate::named_wire_record!(T_OperationReportJobResult {
    #[serde(rename = "appended", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_appended: bool,
    #[serde(rename = "timedOut", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_timedOut: bool,
    #[serde(rename = "cancelled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cancelled: bool,
});
