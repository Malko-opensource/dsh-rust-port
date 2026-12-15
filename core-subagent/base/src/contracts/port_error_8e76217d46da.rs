#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_SkillErrorCode {
    #[serde(rename = "SKILL_NOT_FOUND")] V_SKILL_NOT_FOUND,
    #[serde(rename = "SKILL_NOT_MODEL_INVOCABLE")] V_SKILL_NOT_MODEL_INVOCABLE,
    #[serde(rename = "SKILL_INVALID_DEFINITION")] V_SKILL_INVALID_DEFINITION,
    #[serde(rename = "SKILL_READ_FAILED")] V_SKILL_READ_FAILED,
}
impl T_SkillErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_SKILL_NOT_FOUND, Self::V_SKILL_NOT_MODEL_INVOCABLE, Self::V_SKILL_INVALID_DEFINITION, Self::V_SKILL_READ_FAILED];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SKILL_NOT_FOUND => "SKILL_NOT_FOUND",
            Self::V_SKILL_NOT_MODEL_INVOCABLE => "SKILL_NOT_MODEL_INVOCABLE",
            Self::V_SKILL_INVALID_DEFINITION => "SKILL_INVALID_DEFINITION",
            Self::V_SKILL_READ_FAILED => "SKILL_READ_FAILED",
        }
    }
}
