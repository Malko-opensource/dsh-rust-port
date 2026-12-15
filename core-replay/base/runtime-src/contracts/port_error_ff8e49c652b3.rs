#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ShellEnvErrorCode {
    #[serde(rename = "SHELL_ENV_CONTRIBUTION_INVALID")] V_SHELL_ENV_CONTRIBUTION_INVALID,
}
impl T_ShellEnvErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_SHELL_ENV_CONTRIBUTION_INVALID];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_SHELL_ENV_CONTRIBUTION_INVALID => "SHELL_ENV_CONTRIBUTION_INVALID",
        }
    }
}
