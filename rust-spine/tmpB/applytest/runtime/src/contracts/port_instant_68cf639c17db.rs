#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_InstantRejection {
    #[serde(rename = "not_rfc3339")] V_not_rfc3339,
    #[serde(rename = "out_of_range")] V_out_of_range,
    #[serde(rename = "not_a_calendar_date")] V_not_a_calendar_date,
    #[serde(rename = "invalid_numeric_offset")] V_invalid_numeric_offset,
}
impl T_InstantRejection {
    pub const ALL: &'static [Self] = &[Self::V_not_rfc3339, Self::V_out_of_range, Self::V_not_a_calendar_date, Self::V_invalid_numeric_offset];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_not_rfc3339 => "not_rfc3339",
            Self::V_out_of_range => "out_of_range",
            Self::V_not_a_calendar_date => "not_a_calendar_date",
            Self::V_invalid_numeric_offset => "invalid_numeric_offset",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_LocalCalendarRejection {
    #[serde(rename = "malformed")] V_malformed,
    #[serde(rename = "out_of_range")] V_out_of_range,
    #[serde(rename = "not_a_calendar_date")] V_not_a_calendar_date,
}
impl T_LocalCalendarRejection {
    pub const ALL: &'static [Self] = &[Self::V_malformed, Self::V_out_of_range, Self::V_not_a_calendar_date];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_malformed => "malformed",
            Self::V_out_of_range => "out_of_range",
            Self::V_not_a_calendar_date => "not_a_calendar_date",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_TimeZoneRejection {
    #[serde(rename = "blank")] V_blank,
    #[serde(rename = "padded")] V_padded,
    #[serde(rename = "not_area_location")] V_not_area_location,
    #[serde(rename = "unsupported")] V_unsupported,
    #[serde(rename = "not_canonical_shape")] V_not_canonical_shape,
}
impl T_TimeZoneRejection {
    pub const ALL: &'static [Self] = &[Self::V_blank, Self::V_padded, Self::V_not_area_location, Self::V_unsupported, Self::V_not_canonical_shape];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_blank => "blank",
            Self::V_padded => "padded",
            Self::V_not_area_location => "not_area_location",
            Self::V_unsupported => "unsupported",
            Self::V_not_canonical_shape => "not_canonical_shape",
        }
    }
}
