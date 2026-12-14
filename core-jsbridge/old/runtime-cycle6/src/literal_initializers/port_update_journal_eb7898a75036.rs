#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_ERROR_CODES() -> Value {
    const LITERAL: D = D::Array(&[D::Text("ETIMEDOUT"),
D::Text("ENOSPC"),
D::Text("ERR_INTERNET_DISCONNECTED"),
D::Text("ERR_CONNECTION_RESET"),
D::Text("ERR_CONNECTION_CLOSED"),
D::Text("ERR_NAME_NOT_RESOLVED"),
D::Text("ERR_UPDATER_INVALID_SIGNATURE"),
D::Text("ERR_UPDATER_CHECKSUM_MISMATCH")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
