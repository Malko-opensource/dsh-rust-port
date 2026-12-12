#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::named_wire_record!(T_ValueSchemaAnnotations {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "default", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_default: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "examples", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_examples: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
});
crate::wire_choices!(N_23_T_StringValueSchemaSpec_f_type, V0 => "string");
crate::named_wire_record!(T_StringValueSchemaSpec {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "default", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_default: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "examples", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_examples: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_23_T_StringValueSchemaSpec_f_type,
    #[serde(rename = "enum", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enum: MaybeMissing<Vec<WireText>>,
    #[serde(rename = "const", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_const: MaybeMissing<WireText>,
});
crate::wire_choices!(N_23_T_NumberValueSchemaSpec_f_type, V0 => "number");
crate::named_wire_record!(T_NumberValueSchemaSpec {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "default", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_default: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "examples", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_examples: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_23_T_NumberValueSchemaSpec_f_type,
    #[serde(rename = "enum", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enum: MaybeMissing<Vec<WireNumber>>,
    #[serde(rename = "const", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_const: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_24_T_IntegerValueSchemaSpec_f_type, V0 => "integer");
crate::named_wire_record!(T_IntegerValueSchemaSpec {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "default", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_default: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "examples", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_examples: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_24_T_IntegerValueSchemaSpec_f_type,
    #[serde(rename = "enum", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enum: MaybeMissing<Vec<WireNumber>>,
    #[serde(rename = "const", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_const: MaybeMissing<WireNumber>,
});
crate::wire_choices!(N_24_T_BooleanValueSchemaSpec_f_type, V0 => "boolean");
crate::named_wire_record!(T_BooleanValueSchemaSpec {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "default", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_default: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "examples", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_examples: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_24_T_BooleanValueSchemaSpec_f_type,
    #[serde(rename = "enum", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enum: MaybeMissing<Vec<bool>>,
    #[serde(rename = "const", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_const: MaybeMissing<bool>,
});
crate::wire_choices!(N_21_T_NullValueSchemaSpec_f_type, V0 => "null");
crate::named_wire_record!(T_NullValueSchemaSpec {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "default", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_default: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "examples", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_examples: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_21_T_NullValueSchemaSpec_f_type,
    #[serde(rename = "enum", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_enum: MaybeMissing<Vec<()>>,
    #[serde(rename = "const", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_const: MaybeMissing<()>,
});
crate::wire_choices!(N_21_T_JsonValueSchemaSpec_f_type, V0 => "json");
crate::named_wire_record!(T_JsonValueSchemaSpec {
    #[serde(rename = "description", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_description: MaybeMissing<WireText>,
    #[serde(rename = "title", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_title: MaybeMissing<WireText>,
    #[serde(rename = "default", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_default: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "examples", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_examples: MaybeMissing<crate::wire_records::port_index_a7bd09005718::T_JsonValue>,
    #[serde(rename = "type", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_type: N_21_T_JsonValueSchemaSpec_f_type,
});
