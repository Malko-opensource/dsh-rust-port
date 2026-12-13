#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_OfficeExtension, V0 => "doc", V1 => "docx", V2 => "xls", V3 => "xlsx", V4 => "ppt", V5 => "pptx");
crate::wire_choices!(T_OfficeKitPriority, V0 => "foreground", V1 => "background");
crate::wire_choices!(T_OfficeImageInputExtension, V0 => "doc", V1 => "docx", V2 => "xls", V3 => "xlsx", V4 => "ppt", V5 => "pptx", V6 => "odt", V7 => "ods", V8 => "odp", V9 => "pdf");
crate::wire_choices!(T_OfficeDocumentExtension, V0 => "doc", V1 => "docx", V2 => "xls", V3 => "xlsx", V4 => "ppt", V5 => "pptx", V6 => "odt", V7 => "ods", V8 => "odp");
crate::wire_choices!(T_OfficeWorkbookExtension, V0 => "xls", V1 => "xlsx", V2 => "ods");
crate::wire_choices!(T_OfficeConversionFormat, V0 => "pdf", V1 => "docx", V2 => "odt", V3 => "txt", V4 => "xlsx", V5 => "ods", V6 => "csv", V7 => "pptx", V8 => "odp");
crate::wire_choices!(T_OfficeRecalculationFormat, V0 => "xlsx", V1 => "ods");
crate::wire_choices!(T_DocumentRenderer, V0 => "libreoffice", V1 => "poppler");
crate::named_wire_record!(T_OfficeOutputTarget {
    #[serde(rename = "owner", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_owner: WireText,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
});
crate::named_wire_record!(T_OfficeFileResult {
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
    #[serde(rename = "bytes", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_bytes: WireNumber,
    #[serde(rename = "pageCount", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pageCount: MaybeMissing<WireNumber>,
    #[serde(rename = "missingFonts", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_missingFonts: Vec<WireText>,
});
crate::wire_choices!(T_OfficeKitErrorCode, V0 => "input-too-large", V1 => "output-too-large", V2 => "invalid-document", V3 => "unsupported-format", V4 => "invalid-output", V5 => "timeout", V6 => "unavailable", V7 => "failed", V8 => "busy", V9 => "source-changed", V10 => "invalid-request");
pub use crate::brands::port_identity_94178a67e275::T_OfficeSourceKey as T_OfficeSourceKey;
pub use crate::brands::port_identity_94178a67e275::T_OfficeKitGeneration as T_OfficeKitGeneration;
pub use crate::brands::port_identity_94178a67e275::T_OfficeKitKey as T_OfficeKitKey;
