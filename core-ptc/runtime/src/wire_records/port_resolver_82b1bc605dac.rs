#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(N_29_N_21_T_OpenInAppIconSource_V0_f_kind, V0 => "app-bundle");
crate::named_wire_record!(N_21_T_OpenInAppIconSource_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_N_21_T_OpenInAppIconSource_V0_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::wire_choices!(N_29_N_21_T_OpenInAppIconSource_V1_f_kind, V0 => "executable");
crate::named_wire_record!(N_21_T_OpenInAppIconSource_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_29_N_21_T_OpenInAppIconSource_V1_f_kind,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
crate::tagged_wire_union!(T_OpenInAppIconSource, "kind",
    V0(N_21_T_OpenInAppIconSource_V0) => ["app-bundle"],
    V1(N_21_T_OpenInAppIconSource_V1) => ["executable"],
);
impl T_OpenInAppIconSource {
    pub fn from_executable(f_path: WireText) -> Self { Self::V1(N_21_T_OpenInAppIconSource_V1 { f_kind: N_29_N_21_T_OpenInAppIconSource_V1_f_kind::V0, f_path }) }
}
crate::named_wire_record!(T_OpenInAppResolvedLaunch {
    #[serde(rename = "launch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_launch: crate::wire_records::port_catalog_99b4c4d1d406::T_OpenInAppLaunch,
    #[serde(rename = "fallbackLaunch", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_fallbackLaunch: MaybeMissing<crate::wire_records::port_catalog_99b4c4d1d406::T_OpenInAppLaunch>,
    #[serde(rename = "icon", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_icon: MaybeMissing<T_OpenInAppIconSource>,
});
crate::wire_choices!(T_OpenInAppLaunchOutcome, V0 => "launched", V1 => "missing", V2 => "failed");
crate::named_wire_record!(T_DesktopEntry {
    #[serde(rename = "exec", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_exec: MaybeMissing<WireText>,
    #[serde(rename = "tryExec", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_tryExec: MaybeMissing<WireText>,
    #[serde(rename = "icon", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_icon: MaybeMissing<WireText>,
});
