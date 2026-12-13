#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_PLATFORM_CHAINS() -> Value {
    const LITERAL: D = D::Object(&[("linux", D::Array(&[D::Text("bwrap"),
D::Text("landlock")])),
("darwin", D::Array(&[D::Text("seatbelt")])),
("win32", D::Array(&[D::Text("windows-acl")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_STATIC_ENFORCEMENT() -> Value {
    const LITERAL: D = D::Object(&[("bwrap", D::Text("full")),
("landlock", D::Text("full")),
("seatbelt", D::Text("full")),
("windows-acl", D::Text("partial"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_DENIAL_SIGNATURES() -> Value {
    const LITERAL: D = D::Object(&[("bwrap", D::Array(&[D::Text("read-only file system")])),
("landlock", D::Array(&[D::Text("permission denied")])),
("seatbelt", D::Array(&[D::Text("operation not permitted")])),
("windows-acl", D::Array(&[D::Text("access is denied"),
D::Text("access to the path"),
D::Text("permission denied"),
D::Text("operation not permitted")])),
("runnerCommand", D::Array(&[D::Text("read-only file system"),
D::Text("permission denied")]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
