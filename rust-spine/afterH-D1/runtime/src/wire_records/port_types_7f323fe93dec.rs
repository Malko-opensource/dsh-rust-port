#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_shape_union!(N_19_T_DshBundleManifest_f_patch, Text(WireText), Array(Vec<WireText>));
crate::named_wire_record!(T_DshBundleManifest {
    #[serde(rename = "platforms", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_platforms: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "patch", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_patch: N_19_T_DshBundleManifest_f_patch,
    #[serde(rename = "listedByDefault", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_listedByDefault: MaybeMissing<bool>,
});
crate::named_wire_record!(T_DshProfileManifest {
    #[serde(rename = "bundles", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bundles: MaybeMissing<Vec<WireText>>,
});
crate::named_wire_record!(T_DshClientManifest {
    #[serde(rename = "platform", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_platform: WireText,
    #[serde(rename = "inject", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_inject: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "immediately", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_immediately: MaybeMissing<bool>,
    #[serde(rename = "external", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_external: MaybeMissing<Vec<WireText>>,
});
crate::named_wire_record!(T_DshManifest {
    #[serde(rename = "manifestVersion", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_manifestVersion: MaybeMissing<crate::wire::LiteralInteger<1>>,
    #[serde(rename = "bundle", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_bundle: MaybeMissing<T_DshBundleManifest>,
    #[serde(rename = "profile", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_profile: MaybeMissing<T_DshProfileManifest>,
    #[serde(rename = "client", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_client: MaybeMissing<T_DshClientManifest>,
});
