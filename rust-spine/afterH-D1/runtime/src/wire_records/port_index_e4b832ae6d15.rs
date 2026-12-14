#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_30_N_8_T_Config_f_desktopPlatform_present, V0 => "darwin", V1 => "win32");
crate::named_wire_record!(T_Config {
    #[serde(rename = "platformOrigin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_platformOrigin: MaybeMissing<WireText>,
    #[serde(rename = "harnessOrigin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_harnessOrigin: MaybeMissing<WireText>,
    #[serde(rename = "desktopPlatform", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_desktopPlatform: MaybeMissing<Nullable<N_30_N_8_T_Config_f_desktopPlatform_present>>,
    #[serde(rename = "embeddedPageDist", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_embeddedPageDist: MaybeMissing<WireText>,
    #[serde(rename = "inferenceOrigin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_inferenceOrigin: MaybeMissing<WireText>,
    #[serde(rename = "allowLoopbackHttp", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_allowLoopbackHttp: MaybeMissing<bool>,
    #[serde(rename = "rewriteBrowserOrigin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_rewriteBrowserOrigin: MaybeMissing<bool>,
    #[serde(rename = "requestHeaders", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestHeaders: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "accountRequestHeaders", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_accountRequestHeaders: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "requestTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requestTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "balanceTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_balanceTimeoutMs: MaybeMissing<WireNumber>,
    #[serde(rename = "logoutMaxRetries", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_logoutMaxRetries: MaybeMissing<WireNumber>,
    #[serde(rename = "logoutRetryDelayMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_logoutRetryDelayMs: MaybeMissing<WireNumber>,
    #[serde(rename = "attemptTimeoutMs", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_attemptTimeoutMs: MaybeMissing<WireNumber>,
});
