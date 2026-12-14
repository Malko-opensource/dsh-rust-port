#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_Config {
    #[serde(rename = "providerName", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_providerName: MaybeMissing<WireText>,
    #[serde(rename = "includeDefaultRoots", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_includeDefaultRoots: MaybeMissing<bool>,
    #[serde(rename = "dshHome", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_dshHome: MaybeMissing<WireText>,
    #[serde(rename = "agentsHome", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_agentsHome: MaybeMissing<WireText>,
    #[serde(rename = "customSkillDirs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_customSkillDirs: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "watch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_watch: MaybeMissing<bool>,
    #[serde(rename = "watchUsePolling", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_watchUsePolling: MaybeMissing<bool>,
    #[serde(rename = "watchStabilityThresholdMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_watchStabilityThresholdMs: MaybeMissing<WireNumber>,
    #[serde(rename = "watchPollIntervalMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_watchPollIntervalMs: MaybeMissing<WireNumber>,
    #[serde(rename = "watchMaxProjects", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_watchMaxProjects: MaybeMissing<WireNumber>,
    #[serde(rename = "watchFollowSymlinks", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_watchFollowSymlinks: MaybeMissing<bool>,
    #[serde(rename = "bundledSkillDir", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bundledSkillDir: MaybeMissing<WireText>,
});
