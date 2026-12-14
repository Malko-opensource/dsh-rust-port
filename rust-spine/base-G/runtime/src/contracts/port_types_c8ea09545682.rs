#![allow(non_camel_case_types)]

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_MarketInstallationStatus {
    #[serde(rename = "not-installed")] V_not_installed,
    #[serde(rename = "installed")] V_installed,
    #[serde(rename = "update-available")] V_update_available,
    #[serde(rename = "different-version")] V_different_version,
    #[serde(rename = "provided")] V_provided,
}
impl T_MarketInstallationStatus {
    pub const ALL: &'static [Self] = &[Self::V_not_installed, Self::V_installed, Self::V_update_available, Self::V_different_version, Self::V_provided];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_not_installed => "not-installed",
            Self::V_installed => "installed",
            Self::V_update_available => "update-available",
            Self::V_different_version => "different-version",
            Self::V_provided => "provided",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum T_PluginDetailOrigin {
    #[serde(rename = "locale")] V_locale,
    #[serde(rename = "readme")] V_readme,
    #[serde(rename = "repository")] V_repository,
}
impl T_PluginDetailOrigin {
    pub const ALL: &'static [Self] = &[Self::V_locale, Self::V_readme, Self::V_repository];
    pub fn as_str(self) -> &'static str {
        match self {
            Self::V_locale => "locale",
            Self::V_readme => "readme",
            Self::V_repository => "repository",
        }
    }
}
