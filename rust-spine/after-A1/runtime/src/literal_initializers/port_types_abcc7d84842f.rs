#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_FS_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("FS_NOT_FOUND"),
D::Text("FS_NOT_DIRECTORY"),
D::Text("FS_NOT_TEXT"),
D::Text("FS_NOT_REGULAR_FILE"),
D::Text("FS_TOO_LARGE"),
D::Text("FS_PERMISSION_DENIED"),
D::Text("FS_SANDBOX_DENIED"),
D::Text("FS_IO_ERROR"),
D::Text("FS_STALE_VERSION"),
D::Text("FS_NOT_OBSERVED"),
D::Text("FS_AMBIGUOUS_EDIT"),
D::Text("FS_EDIT_NOT_FOUND"),
D::Text("FS_ABORTED"),
D::Text("FS_PATCH_MISMATCH"),
D::Text("FS_SAME_TARGET"),
D::Text("FS_ALREADY_EXISTS")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
