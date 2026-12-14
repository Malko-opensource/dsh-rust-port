#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ClientSourceContentKind {
    #[serde(rename = "source")] V_source,
    #[serde(rename = "source-map")] V_source_map,
}
impl T_ClientSourceContentKind {
    pub const ALL: &'static [Self] = &[Self::V_source, Self::V_source_map];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_source => "source",
            Self::V_source_map => "source-map",
        }
    }
}
