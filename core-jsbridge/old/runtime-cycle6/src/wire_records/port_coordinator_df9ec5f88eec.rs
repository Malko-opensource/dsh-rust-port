#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_SessionTelemetryCapture, V0 => "live", V1 => "on-demand");
crate::named_wire_record!(T_SessionTelemetryCaptureOptions {
    #[serde(rename = "capture", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_capture: MaybeMissing<T_SessionTelemetryCapture>,
    #[serde(rename = "includeHistory", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_includeHistory: MaybeMissing<bool>,
});
