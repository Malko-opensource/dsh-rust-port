#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_ContextForm {
    #[serde(rename = "instructions")] V_instructions,
    #[serde(rename = "catalog")] V_catalog,
    #[serde(rename = "snapshot")] V_snapshot,
    #[serde(rename = "notice")] V_notice,
    #[serde(rename = "relay")] V_relay,
    #[serde(rename = "recall")] V_recall,
}
impl T_ContextForm {
    pub const ALL: &'static [Self] = &[Self::V_instructions, Self::V_catalog, Self::V_snapshot, Self::V_notice, Self::V_relay, Self::V_recall];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_instructions => "instructions",
            Self::V_catalog => "catalog",
            Self::V_snapshot => "snapshot",
            Self::V_notice => "notice",
            Self::V_relay => "relay",
            Self::V_recall => "recall",
        }
    }
}
