#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_BUILT_IN_PRESET_KEYS() -> Value {
    const LITERAL: D = D::Object(&[("standard", D::Object(&[("name", D::Text("presetStandardName")),
("description", D::Text("presetStandardDescription"))])),
("ptc", D::Object(&[("name", D::Text("presetPtcName")),
("description", D::Text("presetPtcDescription"))])),
("minimal", D::Object(&[("name", D::Text("presetMinimalName")),
("description", D::Text("presetMinimalDescription"))])),
("cordis", D::Object(&[("name", D::Text("presetCordisName")),
("description", D::Text("presetCordisDescription"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
