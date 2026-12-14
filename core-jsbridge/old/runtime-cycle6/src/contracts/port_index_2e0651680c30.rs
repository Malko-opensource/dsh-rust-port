#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SessionTitleAutomaticMode {
    #[serde(rename = "first-prompt")] V_first_prompt,
    #[serde(rename = "all-prompts")] V_all_prompts,
}
impl T_SessionTitleAutomaticMode {
    pub const ALL: &'static [Self] = &[Self::V_first_prompt, Self::V_all_prompts];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_first_prompt => "first-prompt",
            Self::V_all_prompts => "all-prompts",
        }
    }
}
