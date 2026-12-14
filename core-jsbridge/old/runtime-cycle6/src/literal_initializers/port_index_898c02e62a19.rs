#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_CAPABILITIES() -> Value {
    const LITERAL: D = D::Object(&[("platform", D::Text("macos")),
("systemInput", D::Bool(true)),
("methods", D::Array(&[D::Text("activate"),
D::Text("click"),
D::Text("drag"),
D::Text("findApps"),
D::Text("getActionSchema"),
D::Text("getApp"),
D::Text("getCapabilities"),
D::Text("getState"),
D::Text("invoke"),
D::Text("launchApp"),
D::Text("listActions"),
D::Text("listApps"),
D::Text("listWindows"),
D::Text("mouseMove"),
D::Text("paste"),
D::Text("performAction"),
D::Text("pressKey"),
D::Text("screenshot"),
D::Text("scroll"),
D::Text("selectText"),
D::Text("sendKeyEvent"),
D::Text("setValue"),
D::Text("show"),
D::Text("toggleMouse"),
D::Text("typeText")])),
("appLevelAccessibility", D::Bool(true)),
("keyboard", D::Array(&[D::Text("app")])),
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
