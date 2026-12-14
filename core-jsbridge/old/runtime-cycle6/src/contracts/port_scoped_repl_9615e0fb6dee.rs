#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ScopedReplBindingKind {
    #[serde(rename = "var")] V_var,
    #[serde(rename = "let")] V_let,
    #[serde(rename = "const")] V_const,
    #[serde(rename = "function")] V_function,
    #[serde(rename = "class")] V_class,
}
impl T_ScopedReplBindingKind {
    pub const ALL: &'static [Self] = &[Self::V_var, Self::V_let, Self::V_const, Self::V_function, Self::V_class];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_var => "var",
            Self::V_let => "let",
            Self::V_const => "const",
            Self::V_function => "function",
            Self::V_class => "class",
        }
    }
}
