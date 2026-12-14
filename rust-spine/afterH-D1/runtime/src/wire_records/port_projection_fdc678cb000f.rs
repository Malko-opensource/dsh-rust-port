#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_CommittedSection {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "order", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_order: WireNumber,
    #[serde(rename = "text", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_text: WireText,
});
crate::named_wire_record!(T_SectionAdmissions {
    #[serde(rename = "sections", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sections: Vec<T_CommittedSection>,
    #[serde(rename = "complete", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_complete: bool,
    #[serde(rename = "needsRebuild", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_needsRebuild: bool,
});
