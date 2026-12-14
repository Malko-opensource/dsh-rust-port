#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_Recovery {
    #[serde(rename = "replace")] V_replace,
    #[serde(rename = "report")] V_report,
}
impl T_Recovery {
    pub const ALL: &'static [Self] = &[Self::V_replace, Self::V_report];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_replace => "replace",
            Self::V_report => "report",
        }
    }
}
