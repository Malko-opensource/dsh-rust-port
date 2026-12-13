#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_OpenInAppAppsPayload {
    #[serde(rename = "apps", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_apps: Vec<WireText>,
});
crate::named_wire_record!(T_OpenInAppOpenPayload {
    #[serde(rename = "app", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_app: WireText,
    #[serde(rename = "path", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_path: WireText,
});
