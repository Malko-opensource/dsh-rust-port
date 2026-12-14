#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_DirectoryPickerBackendKind, V0 => "native", V1 => "browse");
crate::named_wire_record!(T_DirectoryPickerEnv {
    #[serde(rename = "DISPLAY", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_DISPLAY: MaybeMissing<WireText>,
    #[serde(rename = "WAYLAND_DISPLAY", default, skip_serializing_if = "MaybeMissing::is_missing")]
    pub f_WAYLAND_DISPLAY: MaybeMissing<WireText>,
});
