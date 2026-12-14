#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_PythonEnvironment, V0 => "workspace-dependencies", V1 => "user");
crate::named_wire_record!(T_Config {
    #[serde(rename = "assetRoot", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_assetRoot: MaybeMissing<WireText>,
    #[serde(rename = "pythonEnvironment", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_pythonEnvironment: MaybeMissing<T_PythonEnvironment>,
});
