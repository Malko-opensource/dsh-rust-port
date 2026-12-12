#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_UpdateDialogView {
    #[serde(rename = "busyButton", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_busyButton: MaybeMissing<WireNumber>,
    #[serde(rename = "revision", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_revision: WireNumber,
    #[serde(rename = "locale", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_locale: WireText,
    #[serde(rename = "title", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_title: WireText,
    #[serde(rename = "message", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_message: WireText,
    #[serde(rename = "detail", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_detail: WireText,
    #[serde(rename = "buttons", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_buttons: Vec<WireText>,
    #[serde(rename = "cancelId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_cancelId: WireNumber,
    #[serde(rename = "closeLabel", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_closeLabel: WireText,
    #[serde(rename = "technicalDetails", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_technicalDetails: WireText,
    #[serde(rename = "technicalDetailsLabel", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_technicalDetailsLabel: WireText,
});
