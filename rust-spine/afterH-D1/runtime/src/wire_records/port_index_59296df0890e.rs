#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SessionTelemetrySeverity, V0 => "info", V1 => "warn", V2 => "error");
crate::wire_choices!(T_SessionTelemetrySharingStatus, V0 => "full", V1 => "feedback-only", V2 => "disabled");
pub use crate::wire_records::port_coordinator_df9ec5f88eec::T_SessionTelemetryCapture as T_SessionTelemetryCapture;
pub use crate::wire_records::port_coordinator_df9ec5f88eec::T_SessionTelemetryCaptureOptions as T_SessionTelemetryCaptureOptions;
