#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_PreviewFixtureManifestEntry {
    #[serde(rename = "id", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_id: WireText,
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
    #[serde(rename = "overlays", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_overlays: Vec<WireText>,
});
crate::named_wire_record!(T_PreviewLink {
    #[serde(rename = "label", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_label: WireText,
    #[serde(rename = "href", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_href: WireText,
});
crate::named_wire_record!(T_PreviewFixtureManifest {
    #[serde(rename = "version", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_version: WireNumber,
    #[serde(rename = "defaultFixture", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_defaultFixture: Nullable<WireText>,
    #[serde(rename = "fixtures", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_fixtures: Vec<T_PreviewFixtureManifestEntry>,
    #[serde(rename = "links", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_links: Vec<T_PreviewLink>,
});
