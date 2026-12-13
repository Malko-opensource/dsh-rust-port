#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_BUILTINS() -> Value {
    const LITERAL: D = D::Object(&[("goal", D::Text("@deepseek-ai/dsh-command-goal")),
("plan", D::Text("@deepseek-ai/dsh-plan-mode")),
("feedback", D::Text("@deepseek-ai/dsh-command-feedback")),
("compact", D::Text("@deepseek-ai/dsh-command-compact")),
("permission", D::Text("@deepseek-ai/dsh-permission-presets")),
("export", D::Text("@deepseek-ai/dsh-session-log-export"))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_builtinCommandTokens() -> Value {
    const LITERAL: D = D::Object(&[("en", D::Object(&[("goal", D::Text("goal")),
("plan", D::Text("plan")),
("feedback", D::Text("feedback")),
("compact", D::Text("compact")),
("permission", D::Text("permission")),
("export", D::Text("export"))])),
("zh", D::Object(&[("goal", D::Text("目标")),
("plan", D::Text("计划")),
("feedback", D::Text("反馈")),
("compact", D::Text("压缩")),
("permission", D::Text("权限")),
("export", D::Text("导出"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
