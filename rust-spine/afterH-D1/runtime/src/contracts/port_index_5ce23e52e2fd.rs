#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LaunchEnvironmentSource {
    #[serde(rename = "process")] V_process,
    #[serde(rename = "project-env")] V_project_env,
    #[serde(rename = "user-env")] V_user_env,
}
impl T_LaunchEnvironmentSource {
    pub const ALL: &'static [Self] = &[Self::V_process, Self::V_project_env, Self::V_user_env];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_process => "process",
            Self::V_project_env => "project-env",
            Self::V_user_env => "user-env",
        }
    }
}
