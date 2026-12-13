#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ImFormatStyle {
    #[serde(rename = "xml")] V_xml,
    #[serde(rename = "line")] V_line,
}
impl T_ImFormatStyle {
    pub const ALL: &'static [Self] = &[Self::V_xml, Self::V_line];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_xml => "xml",
            Self::V_line => "line",
        }
    }
}
