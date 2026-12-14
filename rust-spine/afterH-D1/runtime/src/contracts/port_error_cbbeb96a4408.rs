#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_DomainErrorCode {
    #[serde(rename = "already-open")] V_already_open,
    #[serde(rename = "facet-unsupported")] V_facet_unsupported,
    #[serde(rename = "invalid-record")] V_invalid_record,
    #[serde(rename = "missing-key")] V_missing_key,
    #[serde(rename = "closed")] V_closed,
}
impl T_DomainErrorCode {
    pub const ALL: &'static [Self] = &[Self::V_already_open, Self::V_facet_unsupported, Self::V_invalid_record, Self::V_missing_key, Self::V_closed];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_already_open => "already-open",
            Self::V_facet_unsupported => "facet-unsupported",
            Self::V_invalid_record => "invalid-record",
            Self::V_missing_key => "missing-key",
            Self::V_closed => "closed",
        }
    }
}
