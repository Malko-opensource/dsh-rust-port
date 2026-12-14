//! Port of `src/prompt.ts`: the fixed report writing rules and the compact summary reader.

use icu_properties::props::Script;
use icu_properties::CodePointMapData;
use serde_json::Value;

use super::records::{parse_array, Summary};
use super::zod::{js_len, js_trim, Check};

/// Fixed writing constraints, also applied with a custom emphasis prompt.
pub const REPORT_STYLE: &str = "Write a report only. Use ASD-STE100 clarity principles in the required language: plain words, active voice, and self-contained sentences. Name the affected capability or problem, the result, and its impact on the goal. Distinguish verified outcomes, findings from inspection, claims, and plans. Use only supported facts.\nState what the work found or changed. For example, write \"Import can erase saved notes without confirmation.\" Give counts only when they answer the user's question, and explain what they measure. Use names a reader can understand without the conversation. Omit internal identifiers, jargon, metaphors, and irrelevant implementation details.\nReturn only JSON: {\"progress\":[\"<result and impact>\",\"<evidence>\",\"<remaining gap or decided next step>\"],\"uncertainties\":[],\"userActions\":[]}. Use 1–4 progress items, normally 3–4 when supported. Make the first item a standalone preview. Use later items for evidence, limits, or a decided next step. Preserve distinct findings in rollups and merge repeated results.\nEach item is plain text on one line, at most 320 characters, or 160 for Chinese or Japanese. List up to two evidenced unresolved decisions in uncertainties. Label recommendations as proposals. List up to two useful actions the user can take in parallel now in userActions. Omit routine approvals and the agent's own work. Use empty arrays for groups with no applicable items.";

/// Why a summary was refused: `JSON.parse` failed, or zod issues.
#[derive(Clone, Debug, PartialEq)]
pub enum SummaryError {
    /// `String(error)` of the parse failure, in V8's `SyntaxError` wording.
    Syntax(String),
    /// zod issues in order.
    Issues(Vec<Value>),
}

impl SummaryError {
    /// The validation issue text `summarizeReport` puts in its repair request.
    pub fn issue_text(&self) -> String {
        match self {
            SummaryError::Syntax(message) => message.clone(),
            SummaryError::Issues(issues) => issues
                .iter()
                .map(|issue| {
                    let path: Vec<String> = issue["path"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|p| match p {
                            Value::String(s) => s.clone(),
                            other => super::json::stringify(other),
                        })
                        .collect();
                    format!(
                        "{}: {}",
                        path.join("."),
                        issue["message"].as_str().unwrap_or("")
                    )
                })
                .collect::<Vec<_>>()
                .join("\n"),
        }
    }
}

fn compact_count(text: &str) -> usize {
    let scripts = CodePointMapData::<Script>::new();
    text.chars()
        .filter(|c| {
            matches!(
                scripts.get(*c),
                Script::Han | Script::Hiragana | Script::Katakana
            )
        })
        .count()
}

fn js_space(c: char) -> bool {
    crate::js_text::space_char(c)
}

/// Strip one leading ```` ```json ```` fence line and one trailing ```` ``` ```` fence.
fn strip_fences(text: &str) -> &str {
    let mut out = text;
    // ^\s*```(?:json)?\s*\n
    let lead = out.trim_start_matches(js_space);
    if let Some(rest) = lead.strip_prefix("```") {
        let rest = rest.strip_prefix("json").unwrap_or(rest);
        // \s* is greedy but must leave a \n to match; backtrack to the last newline in the run.
        let run_len = rest.len() - rest.trim_start_matches(js_space).len();
        if let Some(nl) = rest[..run_len].rfind('\n') {
            out = &rest[nl + 1..];
        }
    }
    // \n```\s*$
    let trimmed = out.trim_end_matches(js_space);
    if let Some(head) = trimmed.strip_suffix("```") {
        if let Some(head) = head.strip_suffix('\n') {
            return head;
        }
    }
    out
}

/// `parseSummary(text, language)`.
pub fn parse_summary(text: &str, language: Option<&str>) -> Result<Summary, SummaryError> {
    let compact = matches!(language, Some("zh-CN" | "ja"));
    let source = strip_fences(text);
    if let Some(error) = super::json::json_parse_error(source) {
        return Err(SummaryError::Syntax(error));
    }
    let value = crate::experimental::liveshare_protocol::js_json::parse(source)
        .ok_or_else(|| SummaryError::Syntax("SyntaxError: Unexpected end of JSON input".into()))?;
    let mut c = Check::new();
    let line = |c: &mut Check, v: Option<&Value>| -> Option<String> {
        let raw = c.string(v)?;
        let value = js_trim(&raw).to_owned();
        let before = c.issues.len();
        c.length(&value, Some(1), Some(if compact { 160 } else { 320 }));
        let len = js_len(&value);
        if !(language.is_some() || len <= 160 || compact_count(&value) * 2 <= len) {
            c.custom("Use at most 160 characters for Chinese or Japanese");
        }
        if value.contains('\n') || value.contains('`') {
            c.custom("Use plain text without newlines or code");
        }
        (c.issues.len() == before).then_some(value)
    };
    let summary = (|| {
        let map = c.object(Some(&value))?;
        let before = c.issues.len();
        let progress = c.at("progress", |c| {
            parse_array(c, map.get("progress"), Some(1), Some(4), line)
        });
        let uncertainties = c.at("uncertainties", |c| {
            parse_array(c, map.get("uncertainties"), None, Some(2), line)
        });
        let user_actions = c.at("userActions", |c| {
            parse_array(c, map.get("userActions"), None, Some(2), line)
        });
        c.strict(map, &["progress", "uncertainties", "userActions"]);
        if c.issues.len() != before {
            return None;
        }
        Some(Summary {
            progress: progress?,
            uncertainties: uncertainties?,
            user_actions: user_actions?,
        })
    })();
    match summary {
        Some(summary) if c.ok() => Ok(summary),
        _ => Err(SummaryError::Issues(c.issues)),
    }
}
