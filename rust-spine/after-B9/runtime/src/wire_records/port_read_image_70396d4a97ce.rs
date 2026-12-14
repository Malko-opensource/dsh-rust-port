#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(N_29_N_16_T_ImageReadValue_f_image_f_originalDimensions {
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
});
crate::named_wire_record!(N_16_T_ImageReadValue_f_image {
    #[serde(rename = "attachmentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachmentId: WireText,
    #[serde(rename = "mediaType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mediaType: crate::wire_records::port_types_ab8501ad3776::T_ImageMediaType,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "originalDimensions", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_originalDimensions: MaybeMissing<N_29_N_16_T_ImageReadValue_f_image_f_originalDimensions>,
});
crate::named_wire_record!(T_ImageReadValue {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "image", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_image: N_16_T_ImageReadValue_f_image,
});
