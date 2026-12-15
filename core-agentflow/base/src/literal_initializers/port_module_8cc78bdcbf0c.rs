#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_builtinModules() -> Value {
    const LITERAL: D = D::Array(&[D::Text("assert"),
D::Text("assert/strict"),
D::Text("async_hooks"),
D::Text("buffer"),
D::Text("child_process"),
D::Text("crypto"),
D::Text("events"),
D::Text("fs"),
D::Text("http"),
D::Text("module"),
D::Text("net"),
D::Text("os"),
D::Text("path"),
D::Text("process"),
D::Text("stream"),
D::Text("tty"),
D::Text("url"),
D::Text("util"),
D::Text("worker_threads")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
