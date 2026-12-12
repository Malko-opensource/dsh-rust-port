#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ExampleMode {
    #[serde(rename = "src")] V_src,
    #[serde(rename = "lib")] V_lib,
}
impl T_ExampleMode {
    pub const ALL: &'static [Self] = &[Self::V_src, Self::V_lib];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_src => "src",
            Self::V_lib => "lib",
        }
    }
}
