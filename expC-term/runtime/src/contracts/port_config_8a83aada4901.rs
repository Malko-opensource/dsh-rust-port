#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ShellDialect {
    #[serde(rename = "bash")] V_bash,
    #[serde(rename = "pwsh")] V_pwsh,
}
impl T_ShellDialect {
    pub const ALL: &'static [Self] = &[Self::V_bash, Self::V_pwsh];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_bash => "bash",
            Self::V_pwsh => "pwsh",
        }
    }
}
