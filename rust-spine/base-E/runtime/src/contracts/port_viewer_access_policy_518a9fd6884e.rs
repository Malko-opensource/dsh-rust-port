#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ReaderWriteAction {
    #[serde(rename = "session/prompt")] V_session_prompt,
    #[serde(rename = "session/cancel")] V_session_cancel,
}
impl T_ReaderWriteAction {
    pub const ALL: &'static [Self] = &[Self::V_session_prompt, Self::V_session_cancel];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_session_prompt => "session/prompt",
            Self::V_session_cancel => "session/cancel",
        }
    }
}
