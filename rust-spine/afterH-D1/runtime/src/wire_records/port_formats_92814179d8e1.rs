#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_OfficeOperationName, V0 => "render", V1 => "convert", V2 => "recalculate");
crate::wire_choices!(T_OfficeFamily, V0 => "text", V1 => "spreadsheet", V2 => "presentation", V3 => "pdf");
crate::named_wire_record!(T_OfficeRenderArgs {
    #[serde(rename = "input", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_input: WireText,
    #[serde(rename = "pages", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pages: MaybeMissing<Vec<WireNumber>>,
    #[serde(rename = "sheet", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sheet: MaybeMissing<WireText>,
    #[serde(rename = "range", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_range: MaybeMissing<WireText>,
    #[serde(rename = "dpi", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_dpi: MaybeMissing<WireNumber>,
    #[serde(rename = "renderer", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_renderer: MaybeMissing<crate::wire_records::port_types_62812a51278a::T_DocumentRenderer>,
});
crate::named_wire_record!(T_OfficeConvertArgs {
    #[serde(rename = "input", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_input: WireText,
    #[serde(rename = "format", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_format: crate::wire_records::port_types_62812a51278a::T_OfficeConversionFormat,
    #[serde(rename = "sheet", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sheet: MaybeMissing<WireText>,
});
crate::named_wire_record!(T_OfficeRecalculateArgs {
    #[serde(rename = "input", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_input: WireText,
    #[serde(rename = "format", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_format: crate::wire_records::port_types_62812a51278a::T_OfficeRecalculationFormat,
});
crate::wire_choices!(T_OfficeToolName, V0 => "document_render", V1 => "document_convert", V2 => "document_recalculate");
