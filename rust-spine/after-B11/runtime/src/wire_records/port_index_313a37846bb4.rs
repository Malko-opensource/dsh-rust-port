#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "thresholds", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_thresholds: MaybeMissing<Vec<WireNumber>>,
    #[serde(rename = "include", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_include: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "exclude", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_exclude: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "restartCountAfter", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_restartCountAfter: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "argumentsPreviewChars", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_argumentsPreviewChars: MaybeMissing<WireNumber>,
});
