#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_FsEscalationArgs {
    #[serde(rename = "sandbox_permissions", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_sandbox_permissions: MaybeMissing<WireText>,
    #[serde(rename = "justification", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_justification: MaybeMissing<WireText>,
});
crate::wire_choices!(N_51_N_24_T_EscalationSchemaFields_f_sandbox_permissions_f_type, V0 => "string");
crate::named_wire_record!(N_24_T_EscalationSchemaFields_f_sandbox_permissions {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_51_N_24_T_EscalationSchemaFields_f_sandbox_permissions_f_type,
    #[serde(rename = "enum", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_enum: Vec<WireText>,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
});
crate::wire_choices!(N_45_N_24_T_EscalationSchemaFields_f_justification_f_type, V0 => "string");
crate::named_wire_record!(N_24_T_EscalationSchemaFields_f_justification {
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_45_N_24_T_EscalationSchemaFields_f_justification_f_type,
    #[serde(rename = "description", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_description: WireText,
});
crate::named_wire_record!(T_EscalationSchemaFields {
    #[serde(rename = "sandbox_permissions", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_sandbox_permissions: N_24_T_EscalationSchemaFields_f_sandbox_permissions,
    #[serde(rename = "justification", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_justification: N_24_T_EscalationSchemaFields_f_justification,
});
