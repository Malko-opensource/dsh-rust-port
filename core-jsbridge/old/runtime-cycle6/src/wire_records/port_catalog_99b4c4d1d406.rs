#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_OpenInAppPlatform, V0 => "darwin", V1 => "win32", V2 => "linux");
crate::wire_choices!(N_25_N_17_T_OpenInAppLaunch_V0_f_kind, V0 => "argv");
crate::named_wire_record!(N_17_T_OpenInAppLaunch_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_OpenInAppLaunch_V0_f_kind,
    #[serde(rename = "command", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_command: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
    #[serde(rename = "env", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_env: MaybeMissing<crate::wire::WireMap<WireText>>,
    #[serde(rename = "windowsHide", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_windowsHide: MaybeMissing<bool>,
});
crate::wire_choices!(N_25_N_17_T_OpenInAppLaunch_V1_f_kind, V0 => "shell-open");
crate::named_wire_record!(N_17_T_OpenInAppLaunch_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_25_N_17_T_OpenInAppLaunch_V1_f_kind,
});
crate::tagged_wire_union!(T_OpenInAppLaunch, "kind",
    V0(N_17_T_OpenInAppLaunch_V0) => ["argv"],
    V1(N_17_T_OpenInAppLaunch_V1) => ["shell-open"],
);
impl T_OpenInAppLaunch {
    pub fn from_argv(f_command: WireText, f_args: Vec<WireText>, f_env: MaybeMissing<crate::wire::WireMap<WireText>>, f_windowsHide: MaybeMissing<bool>) -> Self { Self::V0(N_17_T_OpenInAppLaunch_V0 { f_kind: N_25_N_17_T_OpenInAppLaunch_V0_f_kind::V0, f_command, f_args, f_env, f_windowsHide }) }
}
crate::wire_choices!(N_26_N_18_T_OpenInAppLocator_V0_f_kind, V0 => "fixed");
crate::named_wire_record!(N_18_T_OpenInAppLocator_V0 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_OpenInAppLocator_V0_f_kind,
    #[serde(rename = "launch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_launch: T_OpenInAppLaunch,
    #[serde(rename = "iconPath", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_iconPath: WireText,
});
crate::wire_choices!(N_26_N_18_T_OpenInAppLocator_V1_f_kind, V0 => "app");
crate::named_wire_record!(N_18_T_OpenInAppLocator_V1 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_OpenInAppLocator_V1_f_kind,
    #[serde(rename = "fsNames", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fsNames: Vec<WireText>,
});
crate::wire_choices!(N_26_N_18_T_OpenInAppLocator_V2_f_kind, V0 => "xcode");
crate::named_wire_record!(N_18_T_OpenInAppLocator_V2 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_OpenInAppLocator_V2_f_kind,
});
crate::wire_choices!(N_26_N_18_T_OpenInAppLocator_V3_f_kind, V0 => "cli");
crate::named_wire_record!(N_18_T_OpenInAppLocator_V3 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_OpenInAppLocator_V3_f_kind,
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
    #[serde(rename = "requiresDesktop", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_requiresDesktop: MaybeMissing<bool>,
});
crate::wire_choices!(N_26_N_18_T_OpenInAppLocator_V4_f_kind, V0 => "file");
crate::named_wire_record!(N_18_T_OpenInAppLocator_V4 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_OpenInAppLocator_V4_f_kind,
    #[serde(rename = "candidates", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_candidates: Vec<WireText>,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
});
crate::wire_choices!(N_26_N_18_T_OpenInAppLocator_V5_f_kind, V0 => "scan");
crate::named_wire_record!(N_18_T_OpenInAppLocator_V5 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_OpenInAppLocator_V5_f_kind,
    #[serde(rename = "root", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_root: WireText,
    #[serde(rename = "namePrefix", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_namePrefix: WireText,
    #[serde(rename = "relativeLauncher", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_relativeLauncher: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
});
crate::wire_choices!(N_26_N_18_T_OpenInAppLocator_V6_f_kind, V0 => "app-paths");
crate::named_wire_record!(N_18_T_OpenInAppLocator_V6 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_OpenInAppLocator_V6_f_kind,
    #[serde(rename = "exe", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_exe: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
});
crate::wire_choices!(N_26_N_18_T_OpenInAppLocator_V7_f_kind, V0 => "install-record");
crate::named_wire_record!(N_18_T_OpenInAppLocator_V7 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_OpenInAppLocator_V7_f_kind,
    #[serde(rename = "displayNamePrefix", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_displayNamePrefix: WireText,
    #[serde(rename = "relativeLauncher", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_relativeLauncher: MaybeMissing<WireText>,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
});
crate::wire_choices!(N_26_N_18_T_OpenInAppLocator_V8_f_kind, V0 => "github-desktop");
crate::named_wire_record!(N_18_T_OpenInAppLocator_V8 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_OpenInAppLocator_V8_f_kind,
    #[serde(rename = "root", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_root: WireText,
});
crate::wire_choices!(N_26_N_18_T_OpenInAppLocator_V9_f_kind, V0 => "desktop");
crate::named_wire_record!(N_18_T_OpenInAppLocator_V9 {
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: N_26_N_18_T_OpenInAppLocator_V9_f_kind,
    #[serde(rename = "desktopId", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_desktopId: WireText,
    #[serde(rename = "args", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_args: Vec<WireText>,
});
crate::tagged_wire_union!(T_OpenInAppLocator, "kind",
    V0(N_18_T_OpenInAppLocator_V0) => ["fixed"],
    V1(N_18_T_OpenInAppLocator_V1) => ["app"],
    V2(N_18_T_OpenInAppLocator_V2) => ["xcode"],
    V3(N_18_T_OpenInAppLocator_V3) => ["cli"],
    V4(N_18_T_OpenInAppLocator_V4) => ["file"],
    V5(N_18_T_OpenInAppLocator_V5) => ["scan"],
    V6(N_18_T_OpenInAppLocator_V6) => ["app-paths"],
    V7(N_18_T_OpenInAppLocator_V7) => ["install-record"],
    V8(N_18_T_OpenInAppLocator_V8) => ["github-desktop"],
    V9(N_18_T_OpenInAppLocator_V9) => ["desktop"],
);
impl T_OpenInAppLocator {
    pub fn from_fixed(f_launch: T_OpenInAppLaunch, f_iconPath: WireText) -> Self { Self::V0(N_18_T_OpenInAppLocator_V0 { f_kind: N_26_N_18_T_OpenInAppLocator_V0_f_kind::V0, f_launch, f_iconPath }) }
    pub fn from_app(f_fsNames: Vec<WireText>) -> Self { Self::V1(N_18_T_OpenInAppLocator_V1 { f_kind: N_26_N_18_T_OpenInAppLocator_V1_f_kind::V0, f_fsNames }) }
    pub fn from_xcode() -> Self { Self::V2(N_18_T_OpenInAppLocator_V2 { f_kind: N_26_N_18_T_OpenInAppLocator_V2_f_kind::V0 }) }
    pub fn from_cli(f_name: WireText, f_args: Vec<WireText>, f_requiresDesktop: MaybeMissing<bool>) -> Self { Self::V3(N_18_T_OpenInAppLocator_V3 { f_kind: N_26_N_18_T_OpenInAppLocator_V3_f_kind::V0, f_name, f_args, f_requiresDesktop }) }
    pub fn from_file(f_candidates: Vec<WireText>, f_args: Vec<WireText>) -> Self { Self::V4(N_18_T_OpenInAppLocator_V4 { f_kind: N_26_N_18_T_OpenInAppLocator_V4_f_kind::V0, f_candidates, f_args }) }
    pub fn from_scan(f_root: WireText, f_namePrefix: WireText, f_relativeLauncher: WireText, f_args: Vec<WireText>) -> Self { Self::V5(N_18_T_OpenInAppLocator_V5 { f_kind: N_26_N_18_T_OpenInAppLocator_V5_f_kind::V0, f_root, f_namePrefix, f_relativeLauncher, f_args }) }
    pub fn from_desktop(f_desktopId: WireText, f_args: Vec<WireText>) -> Self { Self::V9(N_18_T_OpenInAppLocator_V9 { f_kind: N_26_N_18_T_OpenInAppLocator_V9_f_kind::V0, f_desktopId, f_args }) }
}
crate::named_wire_record!(T_OpenInAppPlatformSpec {
    #[serde(rename = "locators", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_locators: Vec<T_OpenInAppLocator>,
    #[serde(rename = "desktopId", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_desktopId: MaybeMissing<WireText>,
});
crate::named_wire_record!(N_14_T_OpenInAppApp_f_platforms {
    #[serde(rename = "darwin", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_darwin: MaybeMissing<T_OpenInAppPlatformSpec>,
    #[serde(rename = "win32", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_win32: MaybeMissing<T_OpenInAppPlatformSpec>,
    #[serde(rename = "linux", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_linux: MaybeMissing<T_OpenInAppPlatformSpec>,
});
crate::named_wire_record!(T_OpenInAppApp {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "platforms", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_platforms: N_14_T_OpenInAppApp_f_platforms,
});
