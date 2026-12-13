#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PythonEnvironment {
    #[serde(rename = "workspace-dependencies")] V_workspace_dependencies,
    #[serde(rename = "user")] V_user,
}
impl T_PythonEnvironment {
    pub const ALL: &'static [Self] = &[Self::V_workspace_dependencies, Self::V_user];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_workspace_dependencies => "workspace-dependencies",
            Self::V_user => "user",
        }
    }
}
