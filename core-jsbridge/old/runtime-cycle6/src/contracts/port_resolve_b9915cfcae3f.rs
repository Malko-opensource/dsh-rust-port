#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DirectoryPickerBackendKind {
    #[serde(rename = "native")] V_native,
    #[serde(rename = "browse")] V_browse,
}
impl T_DirectoryPickerBackendKind {
    pub const ALL: &'static [Self] = &[Self::V_native, Self::V_browse];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_native => "native",
            Self::V_browse => "browse",
        }
    }
}
