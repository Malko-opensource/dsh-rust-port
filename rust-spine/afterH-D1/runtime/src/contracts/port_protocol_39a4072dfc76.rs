#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_FilesystemOperation {
    #[serde(rename = "stat")] V_stat,
    #[serde(rename = "list")] V_list,
    #[serde(rename = "readText")] V_readText,
    #[serde(rename = "writeText")] V_writeText,
    #[serde(rename = "mkdir")] V_mkdir,
    #[serde(rename = "remove")] V_remove,
    #[serde(rename = "rename")] V_rename,
}
impl T_FilesystemOperation {
    pub const ALL: &'static [Self] = &[Self::V_stat, Self::V_list, Self::V_readText, Self::V_writeText, Self::V_mkdir, Self::V_remove, Self::V_rename];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_stat => "stat",
            Self::V_list => "list",
            Self::V_readText => "readText",
            Self::V_writeText => "writeText",
            Self::V_mkdir => "mkdir",
            Self::V_remove => "remove",
            Self::V_rename => "rename",
        }
    }
}
