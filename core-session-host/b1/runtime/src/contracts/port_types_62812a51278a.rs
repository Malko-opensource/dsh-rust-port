#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeExtension {
    #[serde(rename = "doc")] V_doc,
    #[serde(rename = "docx")] V_docx,
    #[serde(rename = "xls")] V_xls,
    #[serde(rename = "xlsx")] V_xlsx,
    #[serde(rename = "ppt")] V_ppt,
    #[serde(rename = "pptx")] V_pptx,
}
impl T_OfficeExtension {
    pub const ALL: &'static [Self] = &[Self::V_doc, Self::V_docx, Self::V_xls, Self::V_xlsx, Self::V_ppt, Self::V_pptx];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_doc => "doc",
            Self::V_docx => "docx",
            Self::V_xls => "xls",
            Self::V_xlsx => "xlsx",
            Self::V_ppt => "ppt",
            Self::V_pptx => "pptx",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeKitPriority {
    #[serde(rename = "foreground")] V_foreground,
    #[serde(rename = "background")] V_background,
}
impl T_OfficeKitPriority {
    pub const ALL: &'static [Self] = &[Self::V_foreground, Self::V_background];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_foreground => "foreground",
            Self::V_background => "background",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeImageInputExtension {
    #[serde(rename = "doc")] V_doc,
    #[serde(rename = "docx")] V_docx,
    #[serde(rename = "xls")] V_xls,
    #[serde(rename = "xlsx")] V_xlsx,
    #[serde(rename = "ppt")] V_ppt,
    #[serde(rename = "pptx")] V_pptx,
    #[serde(rename = "odt")] V_odt,
    #[serde(rename = "ods")] V_ods,
    #[serde(rename = "odp")] V_odp,
    #[serde(rename = "pdf")] V_pdf,
}
impl T_OfficeImageInputExtension {
    pub const ALL: &'static [Self] = &[Self::V_doc, Self::V_docx, Self::V_xls, Self::V_xlsx, Self::V_ppt, Self::V_pptx, Self::V_odt, Self::V_ods, Self::V_odp, Self::V_pdf];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_doc => "doc",
            Self::V_docx => "docx",
            Self::V_xls => "xls",
            Self::V_xlsx => "xlsx",
            Self::V_ppt => "ppt",
            Self::V_pptx => "pptx",
            Self::V_odt => "odt",
            Self::V_ods => "ods",
            Self::V_odp => "odp",
            Self::V_pdf => "pdf",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeDocumentExtension {
    #[serde(rename = "doc")] V_doc,
    #[serde(rename = "docx")] V_docx,
    #[serde(rename = "xls")] V_xls,
    #[serde(rename = "xlsx")] V_xlsx,
    #[serde(rename = "ppt")] V_ppt,
    #[serde(rename = "pptx")] V_pptx,
    #[serde(rename = "odt")] V_odt,
    #[serde(rename = "ods")] V_ods,
    #[serde(rename = "odp")] V_odp,
}
impl T_OfficeDocumentExtension {
    pub const ALL: &'static [Self] = &[Self::V_doc, Self::V_docx, Self::V_xls, Self::V_xlsx, Self::V_ppt, Self::V_pptx, Self::V_odt, Self::V_ods, Self::V_odp];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_doc => "doc",
            Self::V_docx => "docx",
            Self::V_xls => "xls",
            Self::V_xlsx => "xlsx",
            Self::V_ppt => "ppt",
            Self::V_pptx => "pptx",
            Self::V_odt => "odt",
            Self::V_ods => "ods",
            Self::V_odp => "odp",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeWorkbookExtension {
    #[serde(rename = "xls")] V_xls,
    #[serde(rename = "xlsx")] V_xlsx,
    #[serde(rename = "ods")] V_ods,
}
impl T_OfficeWorkbookExtension {
    pub const ALL: &'static [Self] = &[Self::V_xls, Self::V_xlsx, Self::V_ods];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_xls => "xls",
            Self::V_xlsx => "xlsx",
            Self::V_ods => "ods",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeConversionFormat {
    #[serde(rename = "pdf")] V_pdf,
    #[serde(rename = "docx")] V_docx,
    #[serde(rename = "odt")] V_odt,
    #[serde(rename = "txt")] V_txt,
    #[serde(rename = "xlsx")] V_xlsx,
    #[serde(rename = "ods")] V_ods,
    #[serde(rename = "csv")] V_csv,
    #[serde(rename = "pptx")] V_pptx,
    #[serde(rename = "odp")] V_odp,
}
impl T_OfficeConversionFormat {
    pub const ALL: &'static [Self] = &[Self::V_pdf, Self::V_docx, Self::V_odt, Self::V_txt, Self::V_xlsx, Self::V_ods, Self::V_csv, Self::V_pptx, Self::V_odp];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_pdf => "pdf",
            Self::V_docx => "docx",
            Self::V_odt => "odt",
            Self::V_txt => "txt",
            Self::V_xlsx => "xlsx",
            Self::V_ods => "ods",
            Self::V_csv => "csv",
            Self::V_pptx => "pptx",
            Self::V_odp => "odp",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeRecalculationFormat {
    #[serde(rename = "xlsx")] V_xlsx,
    #[serde(rename = "ods")] V_ods,
}
impl T_OfficeRecalculationFormat {
    pub const ALL: &'static [Self] = &[Self::V_xlsx, Self::V_ods];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_xlsx => "xlsx",
            Self::V_ods => "ods",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DocumentRenderer {
    #[serde(rename = "libreoffice")] V_libreoffice,
    #[serde(rename = "poppler")] V_poppler,
}
impl T_DocumentRenderer {
    pub const ALL: &'static [Self] = &[Self::V_libreoffice, Self::V_poppler];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_libreoffice => "libreoffice",
            Self::V_poppler => "poppler",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeKitErrorCode {
    #[serde(rename = "input-too-large")] V_input_too_large,
    #[serde(rename = "output-too-large")] V_output_too_large,
    #[serde(rename = "invalid-document")] V_invalid_document,
    #[serde(rename = "unsupported-format")] V_unsupported_format,
    #[serde(rename = "invalid-output")] V_invalid_output,
    #[serde(rename = "timeout")] V_timeout,
    #[serde(rename = "unavailable")] V_unavailable,
    #[serde(rename = "failed")] V_failed,
    #[serde(rename = "busy")] V_busy,
    #[serde(rename = "source-changed")] V_source_changed,
    #[serde(rename = "invalid-request")] V_invalid_request,
}
impl T_OfficeKitErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_input_too_large, Self::V_output_too_large, Self::V_invalid_document, Self::V_unsupported_format, Self::V_invalid_output, Self::V_timeout, Self::V_unavailable, Self::V_failed, Self::V_busy, Self::V_source_changed, Self::V_invalid_request];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_input_too_large => "input-too-large",
            Self::V_output_too_large => "output-too-large",
            Self::V_invalid_document => "invalid-document",
            Self::V_unsupported_format => "unsupported-format",
            Self::V_invalid_output => "invalid-output",
            Self::V_timeout => "timeout",
            Self::V_unavailable => "unavailable",
            Self::V_failed => "failed",
            Self::V_busy => "busy",
            Self::V_source_changed => "source-changed",
            Self::V_invalid_request => "invalid-request",
        }
    }
}
