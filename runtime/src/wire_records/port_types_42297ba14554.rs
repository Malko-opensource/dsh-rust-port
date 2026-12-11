#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
pub type T_OfficeDocumentId = crate::brands::port_types_42297ba14554::T_OfficeDocumentId;
pub type T_OfficeClientId = crate::brands::port_types_42297ba14554::T_OfficeClientId;
crate::wire_choices!(T_OfficeRenderBackend, V0 => "ganesh", V1 => "graphite");
crate::wire_choices!(T_OfficeLoadingStage, V0 => "fonts", V1 => "engine", V2 => "document");
crate::named_wire_record!(T_Rect {
    #[serde(rename = "x", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_x: WireNumber,
    #[serde(rename = "y", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_y: WireNumber,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
});
crate::named_wire_record!(T_OfficeViewport {
    #[serde(rename = "x", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_x: WireNumber,
    #[serde(rename = "y", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_y: WireNumber,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
    #[serde(rename = "pixelSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pixelSize: WireNumber,
    #[serde(rename = "twipSize", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_twipSize: WireNumber,
});
crate::wire_choices!(N_20_T_OfficeDocumentInfo_f_documentType, V0 => "text", V1 => "spreadsheet", V2 => "presentation");
crate::named_wire_record!(N_33_N_20_T_OfficeDocumentInfo_f_parts_item {
    #[serde(rename = "index", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_index: WireNumber,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(T_OfficeDocumentInfo {
    #[serde(rename = "documentType", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_documentType: N_20_T_OfficeDocumentInfo_f_documentType,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
    #[serde(rename = "part", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_part: WireNumber,
    #[serde(rename = "rectangles", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rectangles: WireText,
    #[serde(rename = "parts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_parts: Vec<N_33_N_20_T_OfficeDocumentInfo_f_parts_item>,
    #[serde(rename = "renderBackend", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_renderBackend: T_OfficeRenderBackend,
});
crate::named_wire_record!(T_OfficeNativeView {
    #[serde(rename = "rx", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rx: crate::brands::port_types_ae49a6996bdd::T_FrameRxId,
    #[serde(rename = "frameTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_frameTimeoutMs: WireNumber,
});
crate::named_wire_record!(T_OfficePreviewAvailability {
    #[serde(rename = "local", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_local: bool,
});
crate::named_wire_record!(T_OfficeDocumentStatus {
    #[serde(rename = "documentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_documentId: T_OfficeDocumentId,
    #[serde(rename = "nativeView", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nativeView: MaybeMissing<T_OfficeNativeView>,
    #[serde(rename = "failed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failed: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_OfficeDocumentGeometry {
    #[serde(rename = "documentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_documentId: T_OfficeDocumentId,
    #[serde(rename = "nativeView", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nativeView: MaybeMissing<T_OfficeNativeView>,
    #[serde(rename = "failed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failed: MaybeMissing<WireText>,
    #[serde(rename = "info", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_info: MaybeMissing<T_OfficeDocumentInfo>,
});
crate::wire_choices!(T_OfficeReconnectTrigger, V0 => "automatic", V1 => "user");
crate::wire_choices!(N_31_N_23_T_OfficeReconnectResult_V0_f_outcome, V0 => "reconnected");
crate::named_wire_record!(N_23_T_OfficeReconnectResult_V0 {
    #[serde(rename = "outcome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcome: N_31_N_23_T_OfficeReconnectResult_V0_f_outcome,
    #[serde(rename = "status", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_status: T_OfficeDocumentStatus,
});
crate::wire_choices!(N_31_N_23_T_OfficeReconnectResult_V1_f_outcome, V0 => "limited");
crate::named_wire_record!(N_23_T_OfficeReconnectResult_V1 {
    #[serde(rename = "outcome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcome: N_31_N_23_T_OfficeReconnectResult_V1_f_outcome,
});
crate::wire_choices!(N_31_N_23_T_OfficeReconnectResult_V2_f_outcome, V0 => "unavailable");
crate::named_wire_record!(N_23_T_OfficeReconnectResult_V2 {
    #[serde(rename = "outcome", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_outcome: N_31_N_23_T_OfficeReconnectResult_V2_f_outcome,
    #[serde(rename = "reason", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reason: WireText,
});
crate::tagged_wire_union!(T_OfficeReconnectResult, "outcome",
    V0(N_23_T_OfficeReconnectResult_V0) => ["reconnected"],
    V1(N_23_T_OfficeReconnectResult_V1) => ["limited"],
    V2(N_23_T_OfficeReconnectResult_V2) => ["unavailable"],
);
impl T_OfficeReconnectResult {
    pub fn from_reconnected(f_status: T_OfficeDocumentStatus) -> Self { Self::V0(N_23_T_OfficeReconnectResult_V0 { f_outcome: N_31_N_23_T_OfficeReconnectResult_V0_f_outcome::V0, f_status }) }
    pub fn from_limited() -> Self { Self::V1(N_23_T_OfficeReconnectResult_V1 { f_outcome: N_31_N_23_T_OfficeReconnectResult_V1_f_outcome::V0 }) }
    pub fn from_unavailable(f_reason: WireText) -> Self { Self::V2(N_23_T_OfficeReconnectResult_V2 { f_outcome: N_31_N_23_T_OfficeReconnectResult_V2_f_outcome::V0, f_reason }) }
}
crate::wire_choices!(N_22_T_OfficeOpenedDocument_f_format, V0 => "docx", V1 => "xlsx", V2 => "pptx");
crate::named_wire_record!(N_22_T_OfficeOpenedDocument_f_rendering {
    #[serde(rename = "operationTimeoutMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_operationTimeoutMs: WireNumber,
    #[serde(rename = "overscanViewports", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_overscanViewports: WireNumber,
    #[serde(rename = "reanchorHysteresis", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_reanchorHysteresis: WireNumber,
    #[serde(rename = "zoomSettleMs", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_zoomSettleMs: WireNumber,
    #[serde(rename = "creditRetryLimit", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_creditRetryLimit: WireNumber,
    #[serde(rename = "maxPagePreviewBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPagePreviewBytes: WireNumber,
});
crate::named_wire_record!(T_OfficeOpenedDocument {
    #[serde(rename = "documentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_documentId: T_OfficeDocumentId,
    #[serde(rename = "nativeView", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nativeView: MaybeMissing<T_OfficeNativeView>,
    #[serde(rename = "failed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failed: MaybeMissing<WireText>,
    #[serde(rename = "info", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_info: T_OfficeDocumentInfo,
    #[serde(rename = "format", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_format: N_22_T_OfficeOpenedDocument_f_format,
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireText,
    #[serde(rename = "rendering", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_rendering: N_22_T_OfficeOpenedDocument_f_rendering,
});
crate::wire_choices!(N_28_N_20_T_OfficeOpenProgress_V0_f_kind, V0 => "stage");
crate::named_wire_record!(N_20_T_OfficeOpenProgress_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_OfficeOpenProgress_V0_f_kind,
    #[serde(rename = "stage", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_stage: T_OfficeLoadingStage,
});
crate::wire_choices!(N_28_N_20_T_OfficeOpenProgress_V1_f_kind, V0 => "opened");
crate::named_wire_record!(N_20_T_OfficeOpenProgress_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_28_N_20_T_OfficeOpenProgress_V1_f_kind,
    #[serde(rename = "document", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_document: T_OfficeOpenedDocument,
});
crate::tagged_wire_union!(T_OfficeOpenProgress, "kind",
    V0(N_20_T_OfficeOpenProgress_V0) => ["stage"],
    V1(N_20_T_OfficeOpenProgress_V1) => ["opened"],
);
impl T_OfficeOpenProgress {
    pub fn from_stage(f_stage: T_OfficeLoadingStage) -> Self { Self::V0(N_20_T_OfficeOpenProgress_V0 { f_kind: N_28_N_20_T_OfficeOpenProgress_V0_f_kind::V0, f_stage }) }
    pub fn from_opened(f_document: T_OfficeOpenedDocument) -> Self { Self::V1(N_20_T_OfficeOpenProgress_V1 { f_kind: N_28_N_20_T_OfficeOpenProgress_V1_f_kind::V0, f_document }) }
}
crate::named_wire_record!(T_OfficeFrameRequest {
    #[serde(rename = "generation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_generation: WireNumber,
});
crate::named_wire_record!(T_OfficePaintRequest {
    #[serde(rename = "x", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_x: WireNumber,
    #[serde(rename = "y", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_y: WireNumber,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
    #[serde(rename = "part", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_part: MaybeMissing<WireNumber>,
    #[serde(rename = "pixelWidth", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pixelWidth: WireNumber,
    #[serde(rename = "pixelHeight", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pixelHeight: WireNumber,
    #[serde(rename = "frame", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_frame: T_OfficeFrameRequest,
});
crate::named_wire_record!(T_OfficeFrameReply {
    #[serde(rename = "documentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_documentId: T_OfficeDocumentId,
    #[serde(rename = "nativeView", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nativeView: MaybeMissing<T_OfficeNativeView>,
    #[serde(rename = "failed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failed: MaybeMissing<WireText>,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
});
crate::named_wire_record!(T_OfficePagePreviewRequest {
    #[serde(rename = "x", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_x: WireNumber,
    #[serde(rename = "y", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_y: WireNumber,
    #[serde(rename = "width", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_width: WireNumber,
    #[serde(rename = "height", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_height: WireNumber,
    #[serde(rename = "part", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_part: MaybeMissing<WireNumber>,
    #[serde(rename = "pixelWidth", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pixelWidth: WireNumber,
    #[serde(rename = "pixelHeight", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pixelHeight: WireNumber,
});
crate::wire_choices!(N_19_T_OfficeHeaderQuery_f_command, V0 => "ViewRowColumnHeaders");
crate::named_wire_record!(T_OfficeHeaderQuery {
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: N_19_T_OfficeHeaderQuery_f_command,
    #[serde(rename = "area", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_area: T_Rect,
});
crate::named_wire_record!(T_OfficeQueryResult {
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: WireText,
});
crate::wire_choices!(N_35_N_27_T_OfficePresentationControl_V0_f_action, V0 => "start");
crate::named_wire_record!(N_27_T_OfficePresentationControl_V0 {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_35_N_27_T_OfficePresentationControl_V0_f_action,
    #[serde(rename = "pixelWidth", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pixelWidth: WireNumber,
    #[serde(rename = "pixelHeight", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pixelHeight: WireNumber,
    #[serde(rename = "part", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_part: WireNumber,
});
crate::wire_choices!(N_35_N_27_T_OfficePresentationControl_V1_f_action, V0 => "resize");
crate::named_wire_record!(N_27_T_OfficePresentationControl_V1 {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_35_N_27_T_OfficePresentationControl_V1_f_action,
    #[serde(rename = "pixelWidth", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pixelWidth: WireNumber,
    #[serde(rename = "pixelHeight", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_pixelHeight: WireNumber,
});
crate::wire_choices!(N_35_N_27_T_OfficePresentationControl_V2_f_action, V0 => "next", V1 => "previous", V2 => "stop");
crate::named_wire_record!(N_27_T_OfficePresentationControl_V2 {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_35_N_27_T_OfficePresentationControl_V2_f_action,
});
crate::wire_choices!(N_35_N_27_T_OfficePresentationControl_V3_f_action, V0 => "pause");
crate::named_wire_record!(N_27_T_OfficePresentationControl_V3 {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_35_N_27_T_OfficePresentationControl_V3_f_action,
    #[serde(rename = "paused", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_paused: bool,
});
crate::wire_choices!(N_35_N_27_T_OfficePresentationControl_V4_f_action, V0 => "stream");
crate::named_wire_record!(N_27_T_OfficePresentationControl_V4 {
    #[serde(rename = "action", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_action: N_35_N_27_T_OfficePresentationControl_V4_f_action,
    #[serde(rename = "enabled", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enabled: bool,
    #[serde(rename = "streamId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_streamId: WireText,
    #[serde(rename = "generation", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_generation: WireNumber,
});
crate::tagged_wire_union!(T_OfficePresentationControl, "action",
    V0(N_27_T_OfficePresentationControl_V0) => ["start"],
    V1(N_27_T_OfficePresentationControl_V1) => ["resize"],
    V2(N_27_T_OfficePresentationControl_V2) => ["next", "previous", "stop"],
    V3(N_27_T_OfficePresentationControl_V3) => ["pause"],
    V4(N_27_T_OfficePresentationControl_V4) => ["stream"],
);
impl T_OfficePresentationControl {
    pub fn from_start(f_pixelWidth: WireNumber, f_pixelHeight: WireNumber, f_part: WireNumber) -> Self { Self::V0(N_27_T_OfficePresentationControl_V0 { f_action: N_35_N_27_T_OfficePresentationControl_V0_f_action::V0, f_pixelWidth, f_pixelHeight, f_part }) }
    pub fn from_resize(f_pixelWidth: WireNumber, f_pixelHeight: WireNumber) -> Self { Self::V1(N_27_T_OfficePresentationControl_V1 { f_action: N_35_N_27_T_OfficePresentationControl_V1_f_action::V0, f_pixelWidth, f_pixelHeight }) }
    pub fn from_pause(f_paused: bool) -> Self { Self::V3(N_27_T_OfficePresentationControl_V3 { f_action: N_35_N_27_T_OfficePresentationControl_V3_f_action::V0, f_paused }) }
    pub fn from_stream(f_enabled: bool, f_streamId: WireText, f_generation: WireNumber) -> Self { Self::V4(N_27_T_OfficePresentationControl_V4 { f_action: N_35_N_27_T_OfficePresentationControl_V4_f_action::V0, f_enabled, f_streamId, f_generation }) }
}
crate::wire_choices!(T_OfficeSelectionFormat, V0 => "text/plain;charset=utf-8", V1 => "text/html");
crate::named_wire_record!(T_OfficeSelectionText {
    #[serde(rename = "documentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_documentId: T_OfficeDocumentId,
    #[serde(rename = "nativeView", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nativeView: MaybeMissing<T_OfficeNativeView>,
    #[serde(rename = "failed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failed: MaybeMissing<WireText>,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::wire_choices!(N_24_T_OfficeSelectionCommand_f_command, V0 => "SelectAll", V1 => "GoToStartOfDoc", V2 => "GoToEndOfDoc", V3 => "GoToCell", V4 => "Copy");
crate::wire_choices!(N_52_N_41_N_24_T_OfficeSelectionCommand_f_arguments_value_f_type, V0 => "string", V1 => "boolean", V2 => "long", V3 => "short", V4 => "float");
crate::wire_shape_union!(N_52_N_41_N_24_T_OfficeSelectionCommand_f_arguments_value_f_value, Text(WireText), Number(WireNumber), Bool(bool));
crate::named_wire_record!(N_41_N_24_T_OfficeSelectionCommand_f_arguments_value {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_52_N_41_N_24_T_OfficeSelectionCommand_f_arguments_value_f_type,
    #[serde(rename = "value", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_value: N_52_N_41_N_24_T_OfficeSelectionCommand_f_arguments_value_f_value,
});
crate::named_wire_record!(T_OfficeSelectionCommand {
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: N_24_T_OfficeSelectionCommand_f_command,
    #[serde(rename = "arguments", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_arguments: crate::wire::WireMap<N_41_N_24_T_OfficeSelectionCommand_f_arguments_value>,
});
crate::wire_choices!(N_30_N_22_T_OfficeSelectionInput_V0_f_op, V0 => "mouse");
crate::wire_integer_choices!(N_30_N_22_T_OfficeSelectionInput_V0_f_type, V0 => 0, V1 => 1, V2 => 2);
crate::named_wire_record!(N_22_T_OfficeSelectionInput_V0 {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_30_N_22_T_OfficeSelectionInput_V0_f_op,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_30_N_22_T_OfficeSelectionInput_V0_f_type,
    #[serde(rename = "x", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_x: WireNumber,
    #[serde(rename = "y", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_y: WireNumber,
    #[serde(rename = "count", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_count: WireNumber,
    #[serde(rename = "buttons", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_buttons: WireNumber,
    #[serde(rename = "modifiers", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_modifiers: WireNumber,
});
crate::wire_choices!(N_30_N_22_T_OfficeSelectionInput_V1_f_op, V0 => "key");
crate::wire_integer_choices!(N_30_N_22_T_OfficeSelectionInput_V1_f_type, V0 => 0, V1 => 1);
crate::named_wire_record!(N_22_T_OfficeSelectionInput_V1 {
    #[serde(rename = "op", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_op: N_30_N_22_T_OfficeSelectionInput_V1_f_op,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_30_N_22_T_OfficeSelectionInput_V1_f_type,
    #[serde(rename = "character", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_character: WireNumber,
    #[serde(rename = "key", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_key: WireNumber,
});
crate::tagged_wire_union!(T_OfficeSelectionInput, "op",
    V0(N_22_T_OfficeSelectionInput_V0) => ["mouse"],
    V1(N_22_T_OfficeSelectionInput_V1) => ["key"],
);
impl T_OfficeSelectionInput {
    pub fn from_mouse(f_type: N_30_N_22_T_OfficeSelectionInput_V0_f_type, f_x: WireNumber, f_y: WireNumber, f_count: WireNumber, f_buttons: WireNumber, f_modifiers: WireNumber) -> Self { Self::V0(N_22_T_OfficeSelectionInput_V0 { f_op: N_30_N_22_T_OfficeSelectionInput_V0_f_op::V0, f_type, f_x, f_y, f_count, f_buttons, f_modifiers }) }
    pub fn from_key(f_type: N_30_N_22_T_OfficeSelectionInput_V1_f_type, f_character: WireNumber, f_key: WireNumber) -> Self { Self::V1(N_22_T_OfficeSelectionInput_V1 { f_op: N_30_N_22_T_OfficeSelectionInput_V1_f_op::V0, f_type, f_character, f_key }) }
}
crate::wire_choices!(N_27_N_19_T_OfficeEngineEvent_V0_f_kind, V0 => "callback");
crate::named_wire_record!(N_19_T_OfficeEngineEvent_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_OfficeEngineEvent_V0_f_kind,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: WireNumber,
    #[serde(rename = "payload", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_payload: WireText,
});
crate::wire_choices!(N_27_N_19_T_OfficeEngineEvent_V1_f_kind, V0 => "presentation");
crate::named_wire_record!(N_19_T_OfficeEngineEvent_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_OfficeEngineEvent_V1_f_kind,
    #[serde(rename = "part", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_part: WireNumber,
    #[serde(rename = "ended", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_ended: bool,
});
crate::wire_choices!(N_27_N_19_T_OfficeEngineEvent_V2_f_kind, V0 => "failure");
crate::named_wire_record!(N_19_T_OfficeEngineEvent_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_27_N_19_T_OfficeEngineEvent_V2_f_kind,
    #[serde(rename = "error", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_error: WireText,
});
crate::tagged_wire_union!(T_OfficeEngineEvent, "kind",
    V0(N_19_T_OfficeEngineEvent_V0) => ["callback"],
    V1(N_19_T_OfficeEngineEvent_V1) => ["presentation"],
    V2(N_19_T_OfficeEngineEvent_V2) => ["failure"],
);
impl T_OfficeEngineEvent {
    pub fn from_callback(f_type: WireNumber, f_payload: WireText) -> Self { Self::V0(N_19_T_OfficeEngineEvent_V0 { f_kind: N_27_N_19_T_OfficeEngineEvent_V0_f_kind::V0, f_type, f_payload }) }
    pub fn from_presentation(f_part: WireNumber, f_ended: bool) -> Self { Self::V1(N_19_T_OfficeEngineEvent_V1 { f_kind: N_27_N_19_T_OfficeEngineEvent_V1_f_kind::V0, f_part, f_ended }) }
    pub fn from_failure(f_error: WireText) -> Self { Self::V2(N_19_T_OfficeEngineEvent_V2 { f_kind: N_27_N_19_T_OfficeEngineEvent_V2_f_kind::V0, f_error }) }
}
crate::named_wire_record!(T_OfficeDocumentEvent {
    #[serde(rename = "documentId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_documentId: T_OfficeDocumentId,
    #[serde(rename = "nativeView", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_nativeView: MaybeMissing<T_OfficeNativeView>,
    #[serde(rename = "failed", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_failed: MaybeMissing<WireText>,
    #[serde(rename = "event", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_event: T_OfficeEngineEvent,
});
