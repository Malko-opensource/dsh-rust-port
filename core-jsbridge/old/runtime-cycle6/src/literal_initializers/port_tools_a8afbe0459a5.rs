#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_IM_TOOLS() -> Value {
    const LITERAL: D = D::Array(&[D::Text("im_read"),
D::Text("im_history"),
D::Text("im_members"),
D::Text("im_send"),
D::Text("im_reply"),
D::Text("im_send_file"),
D::Text("im_read_image"),
D::Text("im_read_file")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
