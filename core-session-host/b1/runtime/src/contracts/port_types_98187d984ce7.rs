#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PtcProgramFormat {
    #[serde(rename = "function-body")] V_function_body,
    #[serde(rename = "repl")] V_repl,
    #[serde(rename = "script")] V_script,
    #[serde(rename = "scoped-repl")] V_scoped_repl,
}
impl T_PtcProgramFormat {
    pub const ALL: &'static [Self] = &[Self::V_function_body, Self::V_repl, Self::V_script, Self::V_scoped_repl];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_function_body => "function-body",
            Self::V_repl => "repl",
            Self::V_script => "script",
            Self::V_scoped_repl => "scoped-repl",
        }
    }
}
