#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_BuiltInPresetCopyKey {
    #[serde(rename = "presetStandardName")] V_presetStandardName,
    #[serde(rename = "presetStandardDescription")] V_presetStandardDescription,
    #[serde(rename = "presetPtcName")] V_presetPtcName,
    #[serde(rename = "presetPtcDescription")] V_presetPtcDescription,
    #[serde(rename = "presetMinimalName")] V_presetMinimalName,
    #[serde(rename = "presetMinimalDescription")] V_presetMinimalDescription,
    #[serde(rename = "presetCordisName")] V_presetCordisName,
    #[serde(rename = "presetCordisDescription")] V_presetCordisDescription,
}
impl T_BuiltInPresetCopyKey {
    pub const ALL: &'static [Self] = &[Self::V_presetStandardName, Self::V_presetStandardDescription, Self::V_presetPtcName, Self::V_presetPtcDescription, Self::V_presetMinimalName, Self::V_presetMinimalDescription, Self::V_presetCordisName, Self::V_presetCordisDescription];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_presetStandardName => "presetStandardName",
            Self::V_presetStandardDescription => "presetStandardDescription",
            Self::V_presetPtcName => "presetPtcName",
            Self::V_presetPtcDescription => "presetPtcDescription",
            Self::V_presetMinimalName => "presetMinimalName",
            Self::V_presetMinimalDescription => "presetMinimalDescription",
            Self::V_presetCordisName => "presetCordisName",
            Self::V_presetCordisDescription => "presetCordisDescription",
        }
    }
}
