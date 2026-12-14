#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_EncodedFileUploadRequest {
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::wire_choices!(N_26_N_18_T_StagedAttachment_V0_f_type, V0 => "file");
crate::named_wire_record!(N_18_T_StagedAttachment_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_N_18_T_StagedAttachment_V0_f_type,
    #[serde(rename = "attachment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachment: crate::wire_records::port_types_ab8501ad3776::T_FileAttachmentRef,
});
crate::wire_choices!(N_26_N_18_T_StagedAttachment_V1_f_type, V0 => "image");
crate::named_wire_record!(N_18_T_StagedAttachment_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_26_N_18_T_StagedAttachment_V1_f_type,
    #[serde(rename = "attachment", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_attachment: crate::wire_records::port_types_ab8501ad3776::T_ImageAttachmentRef,
    #[serde(rename = "encodedBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_encodedBytes: WireNumber,
});
crate::tagged_wire_union!(T_StagedAttachment, "type",
    V0(N_18_T_StagedAttachment_V0) => ["file"],
    V1(N_18_T_StagedAttachment_V1) => ["image"],
);
impl T_StagedAttachment {
    pub fn from_file(f_attachment: crate::wire_records::port_types_ab8501ad3776::T_FileAttachmentRef) -> Self { Self::V0(N_18_T_StagedAttachment_V0 { f_type: N_26_N_18_T_StagedAttachment_V0_f_type::V0, f_attachment }) }
    pub fn from_image(f_attachment: crate::wire_records::port_types_ab8501ad3776::T_ImageAttachmentRef, f_encodedBytes: WireNumber) -> Self { Self::V1(N_18_T_StagedAttachment_V1 { f_type: N_26_N_18_T_StagedAttachment_V1_f_type::V0, f_attachment, f_encodedBytes }) }
}
