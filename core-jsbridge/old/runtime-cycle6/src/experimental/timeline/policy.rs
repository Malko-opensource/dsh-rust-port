//! Port of `src/policy.ts`: Timeline limits, report cadence and output languages.

pub const TIMELINE_CONFIG_ID: &str = "timeline-experimental";
pub const MINUTE_MS: f64 = 60_000.0;
pub const PROMPT_LIMIT: usize = 32_768;
/// `defaultReportCadence`: 15-minute intervals rolled up by 4 and 4.
pub const DEFAULT_REPORT_INTERVAL_MS: f64 = 15.0 * MINUTE_MS;
pub const DEFAULT_ROLLUP_FACTORS: [f64; 2] = [4.0, 4.0];
pub const HISTORY_MS: f64 = 7.0 * 24.0 * 60.0 * MINUTE_MS;
pub const MAX_ANNOTATIONS: usize = 512;
pub const OUTPUT_LANGUAGES: [&str; 8] = ["en", "zh-CN", "ja", "es", "fr", "de", "ru", "pt"];
pub const LANGUAGES: [&str; 10] = [
    "ui", "chat", "en", "zh-CN", "ja", "es", "fr", "de", "ru", "pt",
];
pub const PROGRESS_PRECISIONS: [u8; 4] = [0, 1, 2, 3];

/// Fixed per-language texts (`languageText[language]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LanguageText {
    pub label: &'static str,
    pub no_activity: &'static str,
    pub priority: &'static str,
}

/// `languageText[language]`; unknown names read as English.
pub fn language_text(language: &str) -> LanguageText {
    let (label, no_activity, priority) = match language {
        "zh-CN" => ("简体中文", "无活动。", "时间线优先级已更改"),
        "ja" => (
            "日本語",
            "活動はありません。",
            "タスクの優先度が変更されました",
        ),
        "es" => (
            "Español",
            "Sin actividad.",
            "Cambió la prioridad de las tareas",
        ),
        "fr" => (
            "Français",
            "Aucune activité.",
            "La priorité des tâches a changé",
        ),
        "de" => ("Deutsch", "Keine Aktivität.", "Aufgabenpriorität geändert"),
        "ru" => ("Русский", "Нет активности.", "Приоритет задач изменён"),
        "pt" => (
            "Português (Brasil)",
            "Sem atividade.",
            "A prioridade das tarefas mudou",
        ),
        _ => ("English", "No activity.", "Timeline priority changed"),
    };
    LanguageText {
        label,
        no_activity,
        priority,
    }
}

/// The output language a browser locale selects.
pub fn app_language(locale: &str) -> &'static str {
    let lower = locale.to_lowercase();
    let primary = lower.split('-').next().unwrap_or("");
    if primary == "zh" {
        return "zh-CN";
    }
    OUTPUT_LANGUAGES
        .into_iter()
        .find(|language| *language == primary)
        .unwrap_or("en")
}

/// The output language a setting resolves to; `None` for `chat` (follow the conversation).
pub fn output_language<'a>(language: &'a str, ui_language: &'a str) -> Option<&'a str> {
    match language {
        "chat" => None,
        "ui" => Some(ui_language),
        other => Some(other),
    }
}

/// `fixedText(language, uiLanguage)`.
pub fn fixed_text(language: &str, ui_language: &str) -> LanguageText {
    language_text(output_language(language, ui_language).unwrap_or(ui_language))
}

pub fn task_language_instruction(language: &str) -> String {
    format!(
        "For Timeline task-tree content only, write titles, descriptions, progress notes, results, and discussion replies in {}. Follow the user's language instructions for all other work and conversation.",
        language_text(language).label
    )
}

pub fn language_instruction(language: &str) -> String {
    format!(
        "All titles, descriptions, user-facing texts must be written in {}.",
        language_text(language).label
    )
}

/// Start of the minute holding `time`.
pub fn minute_at(time: f64) -> f64 {
    (time / MINUTE_MS).floor() * MINUTE_MS
}
