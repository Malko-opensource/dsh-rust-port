#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "maxResponseBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxResponseBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxBodyChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxBodyChars: MaybeMissing<WireNumber>,
    #[serde(rename = "timeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_timeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxRedirects", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxRedirects: MaybeMissing<WireNumber>,
    #[serde(rename = "userAgent", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_userAgent: MaybeMissing<WireText>,
});
pub use crate::wire_records::port_provider_5bc9de8a587c::T_HttpFetchLimits as T_HttpFetchLimits;
