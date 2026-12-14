#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ModTier {
    #[serde(rename = "prepend")] V_prepend,
    #[serde(rename = "user")] V_user,
    #[serde(rename = "append")] V_append,
    #[serde(rename = "builtin")] V_builtin,
    #[serde(rename = "core")] V_core,
}
impl T_ModTier {
    pub const ALL: &'static [Self] = &[Self::V_prepend, Self::V_user, Self::V_append, Self::V_builtin, Self::V_core];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_prepend => "prepend",
            Self::V_user => "user",
            Self::V_append => "append",
            Self::V_builtin => "builtin",
            Self::V_core => "core",
        }
    }
}
