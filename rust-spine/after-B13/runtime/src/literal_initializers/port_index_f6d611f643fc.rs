#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CAPABILITIES() -> Value {
    const LITERAL: D = D::Object(&[("platform", D::Text("windows")),
("methods", D::Array(&[D::Text("getCapabilities"),
D::Text("listApps"),
D::Text("findApps"),
D::Text("getApp"),
D::Text("launchApp"),
D::Text("activate"),
D::Text("show"),
D::Text("listWindows"),
D::Text("getState"),
D::Text("listActions"),
D::Text("getActionSchema"),
D::Text("performAction"),
D::Text("invoke"),
D::Text("mouseMove"),
D::Text("toggleMouse"),
D::Text("click"),
D::Text("setValue"),
D::Text("selectText"),
D::Text("typeText"),
D::Text("paste"),
D::Text("pressKey"),
D::Text("sendKeyEvent"),
D::Text("scroll"),
D::Text("drag"),
D::Text("screenshot")])),
("appLevelAccessibility", D::Bool(false)),
("keyboard", D::Array(&[D::Text("window")])),
("browser", D::Bool(false)),
("coordinateSpace", D::Text("screenshot-pixels"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_inject() -> Value {
    const LITERAL: D = D::Array(&[D::Text("computerUse"),
D::Text("tools"),
D::Text("systemPrompt"),
D::Text("subprocess"),
D::Text("agents")]);
    crate::data_values::instantiate_literal(&LITERAL)
}
