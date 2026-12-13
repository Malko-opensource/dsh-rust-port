#![allow(non_camel_case_types, non_snake_case, unused_imports)]
use crate::wire::{WireText, WireNumber, MaybeMissing, Nullable, True, False};
crate::wire_choices!(T_StorageErrorCode, V0 => "backend-not-found", V1 => "form-not-mounted", V2 => "duplicate-backend", V3 => "duplicate-mount", V4 => "version-mismatch", V5 => "malformed-medium", V6 => "unknown-state", V7 => "closed");
