#![allow(non_snake_case,dead_code)]

use crate::data_values::{Declaration as D,Value};

pub fn init_outputLanguages() -> Value {
    const LITERAL: D = D::Array(&[D::Text("en"),
D::Text("zh-CN"),
D::Text("ja"),
D::Text("es"),
D::Text("fr"),
D::Text("de"),
D::Text("ru"),
D::Text("pt")]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_languageText() -> Value {
    const LITERAL: D = D::Object(&[("en", D::Object(&[("label", D::Text("English")),
("noActivity", D::Text("No activity.")),
("priority", D::Text("Timeline priority changed"))])),
("zh-CN", D::Object(&[("label", D::Text("简体中文")),
("noActivity", D::Text("无活动。")),
("priority", D::Text("时间线优先级已更改"))])),
("ja", D::Object(&[("label", D::Text("日本語")),
("noActivity", D::Text("活動はありません。")),
("priority", D::Text("タスクの優先度が変更されました"))])),
("es", D::Object(&[("label", D::Text("Español")),
("noActivity", D::Text("Sin actividad.")),
("priority", D::Text("Cambió la prioridad de las tareas"))])),
("fr", D::Object(&[("label", D::Text("Français")),
("noActivity", D::Text("Aucune activité.")),
("priority", D::Text("La priorité des tâches a changé"))])),
("de", D::Object(&[("label", D::Text("Deutsch")),
("noActivity", D::Text("Keine Aktivität.")),
("priority", D::Text("Aufgabenpriorität geändert"))])),
("ru", D::Object(&[("label", D::Text("Русский")),
("noActivity", D::Text("Нет активности.")),
("priority", D::Text("Приоритет задач изменён"))])),
("pt", D::Object(&[("label", D::Text("Português (Brasil)")),
("noActivity", D::Text("Sem atividade.")),
("priority", D::Text("A prioridade das tarefas mudou"))]))]);
    crate::data_values::instantiate_literal(&LITERAL)
}

pub fn init_progressPrecisions() -> Value {
    const LITERAL: D = D::Array(&[D::Number(f64::from_bits(0x0000000000000000)),
D::Number(f64::from_bits(0x3ff0000000000000)),
D::Number(f64::from_bits(0x4000000000000000)),
D::Number(f64::from_bits(0x4008000000000000))]);
    crate::data_values::instantiate_literal(&LITERAL)
}
