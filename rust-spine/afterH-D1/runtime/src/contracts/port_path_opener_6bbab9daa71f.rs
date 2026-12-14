#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_NativeFileManager {
    #[serde(rename = "finder")] V_finder,
    #[serde(rename = "explorer")] V_explorer,
    #[serde(rename = "directory")] V_directory,
}
impl T_NativeFileManager {
    pub const ALL: &'static [Self] = &[Self::V_finder, Self::V_explorer, Self::V_directory];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_finder => "finder",
            Self::V_explorer => "explorer",
            Self::V_directory => "directory",
        }
    }
}
