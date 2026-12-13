#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeOperationName {
    #[serde(rename = "render")] V_render,
    #[serde(rename = "convert")] V_convert,
    #[serde(rename = "recalculate")] V_recalculate,
}
impl T_OfficeOperationName {
    pub const ALL: &'static [Self] = &[Self::V_render, Self::V_convert, Self::V_recalculate];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_render => "render",
            Self::V_convert => "convert",
            Self::V_recalculate => "recalculate",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeFamily {
    #[serde(rename = "text")] V_text,
    #[serde(rename = "spreadsheet")] V_spreadsheet,
    #[serde(rename = "presentation")] V_presentation,
    #[serde(rename = "pdf")] V_pdf,
}
impl T_OfficeFamily {
    pub const ALL: &'static [Self] = &[Self::V_text, Self::V_spreadsheet, Self::V_presentation, Self::V_pdf];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_text => "text",
            Self::V_spreadsheet => "spreadsheet",
            Self::V_presentation => "presentation",
            Self::V_pdf => "pdf",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_OfficeToolName {
    #[serde(rename = "document_render")] V_document_render,
    #[serde(rename = "document_convert")] V_document_convert,
    #[serde(rename = "document_recalculate")] V_document_recalculate,
}
impl T_OfficeToolName {
    pub const ALL: &'static [Self] = &[Self::V_document_render, Self::V_document_convert, Self::V_document_recalculate];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_document_render => "document_render",
            Self::V_document_convert => "document_convert",
            Self::V_document_recalculate => "document_recalculate",
        }
    }
}
