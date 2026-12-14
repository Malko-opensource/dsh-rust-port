#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TeamTaskGraphViolation {
    #[serde(rename = "missing")] V_missing,
    #[serde(rename = "duplicate")] V_duplicate,
    #[serde(rename = "cycle")] V_cycle,
}
impl T_TeamTaskGraphViolation {
    pub const ALL: &'static [Self] = &[Self::V_missing, Self::V_duplicate, Self::V_cycle];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_missing => "missing",
            Self::V_duplicate => "duplicate",
            Self::V_cycle => "cycle",
        }
    }
}
