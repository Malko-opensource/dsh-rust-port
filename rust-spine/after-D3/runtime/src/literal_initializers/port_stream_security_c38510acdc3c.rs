#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_SSH_STREAM_TLS_OPTIONS() -> Value {
    const LITERAL: D = D::Object(&[("ciphers", D::Text("PSK-AES256-GCM-SHA384")),
("minVersion", D::Text("TLSv1.2")),
("maxVersion", D::Text("TLSv1.2"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
