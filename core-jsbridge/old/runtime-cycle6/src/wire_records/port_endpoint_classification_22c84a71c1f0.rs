#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_ViewerEndpointClass, V0 => "reader-global-read", V1 => "reader-session-read", V2 => "reader-workspace-read", V3 => "reader-session-input", V4 => "reader-fork", V5 => "reader-child-rename", V6 => "always-allowed", V7 => "plugin-offered", V8 => "owner-only");
