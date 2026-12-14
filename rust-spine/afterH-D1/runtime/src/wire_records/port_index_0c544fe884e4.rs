#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "dshHome", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_dshHome: MaybeMissing<WireText>,
    #[serde(rename = "maxImageBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxImageBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxImagesPerMessage", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxImagesPerMessage: MaybeMissing<WireNumber>,
    #[serde(rename = "maxMessageImageBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxMessageImageBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "maxImagePixels", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxImagePixels: MaybeMissing<WireNumber>,
    #[serde(rename = "maxImageDimension", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_maxImageDimension: MaybeMissing<WireNumber>,
    #[serde(rename = "normalizedImageMaxPixels", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_normalizedImageMaxPixels: MaybeMissing<WireNumber>,
    #[serde(rename = "normalizedImageMaxDimension", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_normalizedImageMaxDimension: MaybeMissing<WireNumber>,
    #[serde(rename = "normalizedImageMaxBytes", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_normalizedImageMaxBytes: MaybeMissing<WireNumber>,
    #[serde(rename = "imageCompressionConcurrency", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_imageCompressionConcurrency: MaybeMissing<WireNumber>,
    #[serde(rename = "requestImageMinShrinkFactor", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestImageMinShrinkFactor: MaybeMissing<WireNumber>,
    #[serde(rename = "requestImageByteHeadroom", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestImageByteHeadroom: MaybeMissing<WireNumber>,
});
pub use crate::wire_records::port_normalization_2b50c336caf9::T_NormalizationPolicy as T_NormalizationPolicy;
pub use crate::wire_records::port_request_image_c3afdbb9d5db::T_RequestImageResizePolicy as T_RequestImageResizePolicy;
