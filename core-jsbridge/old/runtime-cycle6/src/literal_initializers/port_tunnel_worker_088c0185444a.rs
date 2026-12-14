#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_WORKER_TRANSPORT_ENV() -> Value {
    const LITERAL: D = D::Array(&[D::Text("NODE_EXTRA_CA_CERTS"),
D::Text("NODE_OPTIONS"),
D::Text("SSL_CERT_FILE"),
D::Text("SSL_CERT_DIR"),
D::Text("HTTP_PROXY"),
D::Text("HTTPS_PROXY"),
D::Text("NO_PROXY"),
D::Text("http_proxy"),
D::Text("https_proxy"),
D::Text("no_proxy")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
