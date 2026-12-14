#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_RecurrenceRejection {
    #[serde(rename = "syntax")] V_syntax,
    #[serde(rename = "time_zone")] V_time_zone,
    #[serde(rename = "density")] V_density,
}
impl T_RecurrenceRejection {
    pub const ALL: &'static [Self] = &[Self::V_syntax, Self::V_time_zone, Self::V_density];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_syntax => "syntax",
            Self::V_time_zone => "time_zone",
            Self::V_density => "density",
        }
    }
}
