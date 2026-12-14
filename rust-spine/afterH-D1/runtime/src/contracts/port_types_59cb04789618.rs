#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LspOperation {
    #[serde(rename = "goToDefinition")] V_goToDefinition,
    #[serde(rename = "findReferences")] V_findReferences,
    #[serde(rename = "goToImplementation")] V_goToImplementation,
    #[serde(rename = "hover")] V_hover,
}
impl T_LspOperation {
    pub const ALL: &'static [Self] = &[Self::V_goToDefinition, Self::V_findReferences, Self::V_goToImplementation, Self::V_hover];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_goToDefinition => "goToDefinition",
            Self::V_findReferences => "findReferences",
            Self::V_goToImplementation => "goToImplementation",
            Self::V_hover => "hover",
        }
    }
}
