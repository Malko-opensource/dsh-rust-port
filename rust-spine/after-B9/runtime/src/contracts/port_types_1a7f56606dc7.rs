#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_BindingOrigin {
    #[serde(rename = "created")] V_created,
    #[serde(rename = "referenced")] V_referenced,
    #[serde(rename = "discovered")] V_discovered,
    #[serde(rename = "tracked")] V_tracked,
}
impl T_BindingOrigin {
    pub const ALL: &'static [Self] = &[Self::V_created, Self::V_referenced, Self::V_discovered, Self::V_tracked];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_created => "created",
            Self::V_referenced => "referenced",
            Self::V_discovered => "discovered",
            Self::V_tracked => "tracked",
        }
    }
}
