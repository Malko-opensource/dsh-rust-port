#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_DetectedImage {
    #[serde(rename = "mediaType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mediaType: crate::wire_records::port_types_ab8501ad3776::T_ImageMediaType,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
    #[serde(rename = "animated", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_animated: bool,
    #[serde(rename = "carriesMetadata", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_carriesMetadata: bool,
    #[serde(rename = "depth", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_depth: WireText,
    #[serde(rename = "space", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_space: WireText,
    #[serde(rename = "hasAlpha", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hasAlpha: bool,
});
crate::named_wire_record!(T_DecodedImageLimits {
    #[serde(rename = "maxPixels", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxPixels: MaybeMissing<WireNumber>,
    #[serde(rename = "maxDimension", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxDimension: MaybeMissing<WireNumber>,
});
