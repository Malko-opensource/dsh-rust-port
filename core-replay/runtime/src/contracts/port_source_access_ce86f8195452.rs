#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_WriteAccessTrigger {
    #[serde(rename = "publish")] V_publish,
    #[serde(rename = "restore")] V_restore,
    #[serde(rename = "mode")] V_mode,
    #[serde(rename = "reader")] V_reader,
    #[serde(rename = "prompt")] V_prompt,
}
impl T_WriteAccessTrigger {
    pub const ALL: &'static [Self] = &[Self::V_publish, Self::V_restore, Self::V_mode, Self::V_reader, Self::V_prompt];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_publish => "publish",
            Self::V_restore => "restore",
            Self::V_mode => "mode",
            Self::V_reader => "reader",
            Self::V_prompt => "prompt",
        }
    }
}
