use crate::data_values::Declaration as D;

pub static DECLARATIONS: &[(&str, bool, bool, D)] = &[
    ("OFFICIAL_CONTEXT_WINDOW", false, false, D::Number(f64::from_bits(0x4130000000000000))),
    ("DEFAULT_MODELS", true, false, D::Array(&[D::Object(&[("id", D::Text("deepseek-flash")),
("name", D::Text("DeepSeek-V4.1-Flash")),
("contextWindow", D::Ref("OFFICIAL_CONTEXT_WINDOW")),
("inputModalities", D::Array(&[D::Text("text"),
D::Text("image")])),
("systemPromptUpdate", D::Text("in-history")),
("toolUpdate", D::Text("addition-only"))]),
D::Object(&[("id", D::Text("deepseek-v4-pro")),
("name", D::Text("DeepSeek-V4-Pro")),
("description", D::Text("Stronger agentic coding, knowledge, and difficult reasoning; suited to complex or quality-critical tasks at higher cost.")),
("contextWindow", D::Ref("OFFICIAL_CONTEXT_WINDOW"))])])),
];
