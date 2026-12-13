#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_25_N_17_T_OfficeOperation_V0_f_kind, V0 => "pdf");
crate::named_wire_record!(N_17_T_OfficeOperation_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_OfficeOperation_V0_f_kind,
});
crate::wire_choices!(N_25_N_17_T_OfficeOperation_V1_f_kind, V0 => "images");
crate::named_wire_record!(N_17_T_OfficeOperation_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_OfficeOperation_V1_f_kind,
    #[serde(rename = "renderer", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_renderer: crate::wire_records::port_types_62812a51278a::T_DocumentRenderer,
    #[serde(rename = "pages", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pages: MaybeMissing<Vec<WireNumber>>,
    #[serde(rename = "sheet", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sheet: MaybeMissing<WireText>,
    #[serde(rename = "range", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_range: MaybeMissing<WireText>,
    #[serde(rename = "dpi", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_dpi: MaybeMissing<WireNumber>,
    #[serde(rename = "maxImages", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxImages: WireNumber,
    #[serde(rename = "maxPixels", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxPixels: WireNumber,
    #[serde(rename = "maxDimension", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxDimension: WireNumber,
    #[serde(rename = "maxBytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_maxBytes: WireNumber,
});
crate::wire_choices!(N_25_N_17_T_OfficeOperation_V2_f_kind, V0 => "convert");
crate::named_wire_record!(N_17_T_OfficeOperation_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_OfficeOperation_V2_f_kind,
    #[serde(rename = "format", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_format: crate::wire_records::port_types_62812a51278a::T_OfficeConversionFormat,
    #[serde(rename = "sheet", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sheet: MaybeMissing<WireText>,
});
crate::wire_choices!(N_25_N_17_T_OfficeOperation_V3_f_kind, V0 => "recalculate");
crate::named_wire_record!(N_17_T_OfficeOperation_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_OfficeOperation_V3_f_kind,
    #[serde(rename = "format", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_format: crate::wire_records::port_types_62812a51278a::T_OfficeRecalculationFormat,
});
crate::tagged_wire_union!(T_OfficeOperation, "kind",
    V0(N_17_T_OfficeOperation_V0) => ["pdf"],
    V1(N_17_T_OfficeOperation_V1) => ["images"],
    V2(N_17_T_OfficeOperation_V2) => ["convert"],
    V3(N_17_T_OfficeOperation_V3) => ["recalculate"],
);
impl T_OfficeOperation {
    pub fn from_pdf() -> Self { Self::V0(N_17_T_OfficeOperation_V0 { f_kind: N_25_N_17_T_OfficeOperation_V0_f_kind::V0 }) }
    pub fn from_images(f_renderer: crate::wire_records::port_types_62812a51278a::T_DocumentRenderer, f_pages: MaybeMissing<Vec<WireNumber>>, f_sheet: MaybeMissing<WireText>, f_range: MaybeMissing<WireText>, f_dpi: MaybeMissing<WireNumber>, f_maxImages: WireNumber, f_maxPixels: WireNumber, f_maxDimension: WireNumber, f_maxBytes: WireNumber) -> Self { Self::V1(N_17_T_OfficeOperation_V1 { f_kind: N_25_N_17_T_OfficeOperation_V1_f_kind::V0, f_renderer, f_pages, f_sheet, f_range, f_dpi, f_maxImages, f_maxPixels, f_maxDimension, f_maxBytes }) }
    pub fn from_convert(f_format: crate::wire_records::port_types_62812a51278a::T_OfficeConversionFormat, f_sheet: MaybeMissing<WireText>) -> Self { Self::V2(N_17_T_OfficeOperation_V2 { f_kind: N_25_N_17_T_OfficeOperation_V2_f_kind::V0, f_format, f_sheet }) }
    pub fn from_recalculate(f_format: crate::wire_records::port_types_62812a51278a::T_OfficeRecalculationFormat) -> Self { Self::V3(N_17_T_OfficeOperation_V3 { f_kind: N_25_N_17_T_OfficeOperation_V3_f_kind::V0, f_format }) }
}
