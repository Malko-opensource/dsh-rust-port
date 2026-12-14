#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_CompletionDelivery, V0 => "quiet", V1 => "wakeup");
crate::named_wire_record!(T_Config {
    #[serde(rename = "waitTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_waitTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "maxWaitTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxWaitTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "completionDelivery", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_completionDelivery: MaybeMissing<T_CompletionDelivery>,
    #[serde(rename = "maxConsecutiveWakes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxConsecutiveWakes: MaybeMissing<WireNumber>,
    #[serde(rename = "inlineOutputBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_inlineOutputBytes: MaybeMissing<WireNumber>,
});
