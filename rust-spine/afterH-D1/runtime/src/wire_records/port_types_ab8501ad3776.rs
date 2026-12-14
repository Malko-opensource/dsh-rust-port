#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ImageMediaType, V0 => "image/png", V1 => "image/jpeg", V2 => "image/webp", V3 => "image/gif");
crate::named_wire_record!(N_20_T_ImageAttachmentRef_f_originalDimensions {
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
});
crate::named_wire_record!(T_ImageAttachmentRef {
    #[serde(rename = "attachmentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId,
    #[serde(rename = "mediaType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mediaType: T_ImageMediaType,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
    #[serde(rename = "originalDimensions", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_originalDimensions: MaybeMissing<N_20_T_ImageAttachmentRef_f_originalDimensions>,
});
crate::named_wire_record!(T_FileAttachmentRef {
    #[serde(rename = "attachmentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachmentId: crate::brands::port_brand_1514b74e0f86::T_AttachmentId,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
});
crate::named_wire_record!(T_EncodedFileAttachment {
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_ImageAttachmentLimits {
    #[serde(rename = "maxImageBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImageBytes: WireNumber,
    #[serde(rename = "maxImagesPerMessage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImagesPerMessage: WireNumber,
    #[serde(rename = "maxMessageImageBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxMessageImageBytes: WireNumber,
    #[serde(rename = "maxImagePixels", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImagePixels: WireNumber,
    #[serde(rename = "maxImageDimension", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImageDimension: WireNumber,
    #[serde(rename = "mediaTypes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mediaTypes: Vec<T_ImageMediaType>,
});
crate::named_wire_record!(T_EncodedImageAttachment {
    #[serde(rename = "mediaType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mediaType: T_ImageMediaType,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::wire_choices!(N_27_N_19_T_PromptContentPart_V0_f_type, V0 => "text");
crate::named_wire_record!(N_19_T_PromptContentPart_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_PromptContentPart_V0_f_type,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_27_N_19_T_PromptContentPart_V1_f_type, V0 => "image");
crate::named_wire_record!(N_19_T_PromptContentPart_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_27_N_19_T_PromptContentPart_V1_f_type,
    #[serde(rename = "mediaType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mediaType: T_ImageMediaType,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::tagged_wire_union!(T_PromptContentPart, "type",
    V0(N_19_T_PromptContentPart_V0) => ["text"],
    V1(N_19_T_PromptContentPart_V1) => ["image"],
);
impl T_PromptContentPart {
    pub fn from_text(f_text: WireText) -> Self { Self::V0(N_19_T_PromptContentPart_V0 { f_type: N_27_N_19_T_PromptContentPart_V0_f_type::V0, f_text }) }
    pub fn from_image(f_mediaType: T_ImageMediaType, f_data: WireText, f_name: MaybeMissing<WireText>) -> Self { Self::V1(N_19_T_PromptContentPart_V1 { f_type: N_27_N_19_T_PromptContentPart_V1_f_type::V0, f_mediaType, f_data, f_name }) }
}
crate::wire_choices!(N_35_N_27_T_AdmittedPromptContentPart_V0_f_type, V0 => "text");
crate::named_wire_record!(N_27_T_AdmittedPromptContentPart_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_35_N_27_T_AdmittedPromptContentPart_V0_f_type,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_35_N_27_T_AdmittedPromptContentPart_V1_f_type, V0 => "image");
crate::named_wire_record!(N_27_T_AdmittedPromptContentPart_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_35_N_27_T_AdmittedPromptContentPart_V1_f_type,
    #[serde(rename = "attachment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachment: T_ImageAttachmentRef,
});
crate::wire_choices!(N_35_N_27_T_AdmittedPromptContentPart_V2_f_type, V0 => "file");
crate::named_wire_record!(N_27_T_AdmittedPromptContentPart_V2 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_35_N_27_T_AdmittedPromptContentPart_V2_f_type,
    #[serde(rename = "attachment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachment: T_FileAttachmentRef,
});
crate::tagged_wire_union!(T_AdmittedPromptContentPart, "type",
    V0(N_27_T_AdmittedPromptContentPart_V0) => ["text"],
    V1(N_27_T_AdmittedPromptContentPart_V1) => ["image"],
    V2(N_27_T_AdmittedPromptContentPart_V2) => ["file"],
);
impl T_AdmittedPromptContentPart {
    pub fn from_text(f_text: WireText) -> Self { Self::V0(N_27_T_AdmittedPromptContentPart_V0 { f_type: N_35_N_27_T_AdmittedPromptContentPart_V0_f_type::V0, f_text }) }
    pub fn from_image(f_attachment: T_ImageAttachmentRef) -> Self { Self::V1(N_27_T_AdmittedPromptContentPart_V1 { f_type: N_35_N_27_T_AdmittedPromptContentPart_V1_f_type::V0, f_attachment }) }
    pub fn from_file(f_attachment: T_FileAttachmentRef) -> Self { Self::V2(N_27_T_AdmittedPromptContentPart_V2 { f_type: N_35_N_27_T_AdmittedPromptContentPart_V2_f_type::V0, f_attachment }) }
}
crate::named_wire_record!(T_ImageRequestTarget {
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
    #[serde(rename = "maxImageBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImageBytes: WireNumber,
    #[serde(rename = "imageTargetBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_imageTargetBytes: WireNumber,
});
pub use crate::brands::port_brand_1514b74e0f86::T_AttachmentId as T_AttachmentId;
pub use crate::brands::port_brand_1514b74e0f86::T_ImageVariantId as T_ImageVariantId;
