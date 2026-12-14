#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_33_N_25_T_CommandSubmitAttachment_V0_f_type, V0 => "image");
crate::named_wire_record!(N_25_T_CommandSubmitAttachment_V0 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_33_N_25_T_CommandSubmitAttachment_V0_f_type,
    #[serde(rename = "mediaType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_mediaType: crate::wire_records::port_types_ab8501ad3776::T_ImageMediaType,
    #[serde(rename = "data", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_data: WireText,
    #[serde(rename = "name", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_name: MaybeMissing<WireText>,
});
crate::wire_choices!(N_33_N_25_T_CommandSubmitAttachment_V1_f_type, V0 => "file");
crate::named_wire_record!(N_25_T_CommandSubmitAttachment_V1 {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_33_N_25_T_CommandSubmitAttachment_V1_f_type,
    #[serde(rename = "receiptId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_receiptId: WireText,
});
crate::tagged_wire_union!(T_CommandSubmitAttachment, "type",
    V0(N_25_T_CommandSubmitAttachment_V0) => ["image"],
    V1(N_25_T_CommandSubmitAttachment_V1) => ["file"],
);
impl T_CommandSubmitAttachment {
    pub fn from_file(f_receiptId: WireText) -> Self { Self::V1(N_25_T_CommandSubmitAttachment_V1 { f_type: N_33_N_25_T_CommandSubmitAttachment_V1_f_type::V0, f_receiptId }) }
}
crate::named_wire_record!(T_CommandInputDescriptor {
    #[serde(rename = "hint", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_hint: WireText,
    #[serde(rename = "attachments", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_attachments: MaybeMissing<bool>,
});
crate::wire_choices!(N_23_N_15_T_CommandResult_V0_f_kind, V0 => "success");
crate::named_wire_record!(N_15_T_CommandResult_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_N_15_T_CommandResult_V0_f_kind,
    #[serde(rename = "text", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_text: MaybeMissing<WireText>,
    #[serde(rename = "sourceEventSeq", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sourceEventSeq: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>,
});
crate::wire_choices!(N_23_N_15_T_CommandResult_V1_f_kind, V0 => "error");
crate::named_wire_record!(N_15_T_CommandResult_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_23_N_15_T_CommandResult_V1_f_kind,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::tagged_wire_union!(T_CommandResult, "kind",
    V0(N_15_T_CommandResult_V0) => ["success"],
    V1(N_15_T_CommandResult_V1) => ["error"],
);
impl T_CommandResult {
    pub fn from_success(f_text: MaybeMissing<WireText>, f_sourceEventSeq: MaybeMissing<crate::brands::port_types_22a48cfd3f08::T_SessionSeq>) -> Self { Self::V0(N_15_T_CommandResult_V0 { f_kind: N_23_N_15_T_CommandResult_V0_f_kind::V0, f_text, f_sourceEventSeq }) }
    pub fn from_error(f_text: WireText) -> Self { Self::V1(N_15_T_CommandResult_V1 { f_kind: N_23_N_15_T_CommandResult_V1_f_kind::V0, f_text }) }
}
crate::named_wire_record!(T_CommandExecution {
    #[serde(rename = "commandId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_commandId: crate::brands::port_brand_dd6afa013d00::T_CommandId,
    #[serde(rename = "result", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_result: T_CommandResult,
});
crate::named_wire_record!(T_CommandDescriptor {
    #[serde(rename = "definitionId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_definitionId: MaybeMissing<crate::brands::port_brand_dd6afa013d00::T_CommandDefinitionId>,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "input", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_input: MaybeMissing<T_CommandInputDescriptor>,
});
crate::wire_choices!(N_30_N_18_T_CommandSourceMap_f_user_f_kind, V0 => "user");
crate::named_wire_record!(N_18_T_CommandSourceMap_f_user {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_30_N_18_T_CommandSourceMap_f_user_f_kind,
});
crate::named_wire_record!(T_CommandSourceMap {
    #[serde(rename = "user", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_user: N_18_T_CommandSourceMap_f_user,
});
pub use crate::brands::port_brand_dd6afa013d00::T_CommandDefinitionId as T_CommandDefinitionId;
pub use crate::brands::port_brand_dd6afa013d00::T_CommandId as T_CommandId;
