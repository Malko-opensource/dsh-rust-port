#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ScopedReplBindingKind, V0 => "var", V1 => "let", V2 => "const", V3 => "function", V4 => "class");
crate::named_wire_record!(T_ScopedReplBinding {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "kind", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_kind: T_ScopedReplBindingKind,
});
crate::named_wire_record!(T_ScopedReplFinalExpression {
    #[serde(rename = "statementStart", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_statementStart: WireNumber,
    #[serde(rename = "expressionStart", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expressionStart: WireNumber,
    #[serde(rename = "expressionEnd", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_expressionEnd: WireNumber,
});
crate::named_wire_record!(T_ScopedReplRedeclaration {
    #[serde(rename = "name", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_name: WireText,
    #[serde(rename = "previous", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_previous: T_ScopedReplBindingKind,
    #[serde(rename = "current", deserialize_with = "serde::Deserialize::deserialize")]
    pub f_current: T_ScopedReplBindingKind,
});
