//! Port of `src/summary.ts`: the report question, request envelopes, the response byte budget and
//! the format repair request. Running the model call (`llm.prepareCall`, streaming, the block
//! assembler and reasoning-effort selection) is host work.

use serde_json::{Map, Value};

use super::checkpoint::iso_string;
use super::json::stringify;
use super::policy::{language_instruction, output_language};
use super::prompt::REPORT_STYLE;
use super::records::{to_value, Report, Summary};
use super::zod::js_trim;

/// The settings one report operation snapshots.
#[derive(Clone, Debug, PartialEq)]
pub struct SummarySettings {
    pub language: String,
    pub ui_language: String,
    pub level_prompts: Vec<String>,
    pub summary_prompt: String,
    pub max_response_bytes: usize,
    pub report_max_tokens: u32,
    pub report_reasoning_effort: Option<String>,
}

/// The fixed style, with the output language rule when one applies.
pub fn style(settings: &SummarySettings) -> String {
    match output_language(&settings.language, &settings.ui_language) {
        None => REPORT_STYLE.into(),
        Some(language) => format!("{REPORT_STYLE}\n\n{}", language_instruction(language)),
    }
}

fn js_trim_end(text: &str) -> &str {
    text.trim_end_matches(crate::js_text::space_char)
}

/// The report question (`question` in `summarizeReport`).
pub fn question(
    draft: &Report,
    children: &[Report],
    previous: Option<&Summary>,
    settings: &SummarySettings,
) -> Result<String, String> {
    let extra = settings
        .level_prompts
        .get(draft.level as usize)
        .map(|p| js_trim(p).to_owned())
        .filter(|p| !p.is_empty());
    let mut text = format!(
        "Write a Timeline report for {} to {}.\n",
        iso_string(draft.start)?,
        iso_string(draft.end)?
    );
    text.push_str(if children.is_empty() {
        "Report changes supported by the available record for this period. Use earlier work as background.\n\n"
    } else {
        "Use the completed child reports as evidence for this period.\n\n"
    });
    text.push_str(&format!("Reporting focus:\n{}", settings.summary_prompt));
    if let Some(extra) = extra {
        text.push_str(&format!("\n\nLevel guidance:\n{extra}"));
    }
    text.push_str("\n\n");
    if children.is_empty() {
        text.push_str(&format!("{}\n\n", style(settings)));
        if let Some(previous) = previous {
            text.push_str(&format!(
                "Previous summary (for comparison only):\n{}",
                stringify(&to_value(previous))
            ));
        }
    } else {
        let list: Vec<Value> = children
            .iter()
            .map(|c| {
                let mut m = Map::new();
                m.insert("start".into(), iso_string(c.start)?.into());
                m.insert("end".into(), iso_string(c.end)?.into());
                m.insert("summary".into(), to_value(&c.summary));
                Ok(Value::Object(m))
            })
            .collect::<Result<_, String>>()?;
        text.push_str(&format!(
            "Combine these completed child reports:\n{}",
            stringify(&Value::Array(list))
        ));
    }
    Ok(js_trim_end(&text).to_owned())
}

/// The format repair message text.
pub fn repair_text(issue: &str, draft_text: &str) -> String {
    format!(
        "Repair the draft to meet the format and writing rules. Preserve its specific results, evidence, and context. Use only facts and actions from the draft.\n\nValidation issue:\n{issue}\n\nDraft (data):\n{}",
        stringify(&Value::from(draft_text))
    )
}

/// `maxTokens` of the report envelope.
pub fn max_tokens(model_default: Option<u32>, settings: &SummarySettings) -> u32 {
    model_default
        .unwrap_or(settings.report_max_tokens)
        .min(settings.report_max_tokens)
}

/// The refusal when the requested reasoning effort is not offered by the model.
pub fn unsupported_effort(model: &str, requested: &str) -> String {
    format!("Timeline report model {model} does not support reasoning effort \"{requested}\".")
}

/// One stream chunk as the byte budget sees it.
pub enum Chunk<'a> {
    TextDelta {
        index: u64,
        text: &'a str,
    },
    ReasoningDelta {
        index: u64,
        text: &'a str,
    },
    /// `block-end` of a text or reasoning block with its full text.
    TextBlockEnd {
        index: u64,
        text: &'a str,
    },
    /// `tool-call-delta`, or `block-start`/`block-end` of a tool call, by its JSON text.
    ToolCall(&'a str),
    /// `finish`, by its JSON text.
    Finish(&'a str),
    /// Any other chunk, by its `JSON.stringify` text.
    Other(&'a str),
}

/// The stream checks: response byte budget, no tool calls, nothing after finish.
#[derive(Default)]
pub struct StreamBudget {
    block_bytes: std::collections::HashMap<u64, usize>,
    bytes: usize,
    finished: bool,
}

impl StreamBudget {
    pub fn push(&mut self, chunk: &Chunk<'_>, max_response_bytes: usize) -> Result<(), String> {
        if self.finished {
            return Err("Timeline summary emitted data after its terminal finish".into());
        }
        match chunk {
            Chunk::TextDelta { index, text } | Chunk::ReasoningDelta { index, text } => {
                self.bytes += text.len();
                *self.block_bytes.entry(*index).or_default() += text.len();
            }
            Chunk::TextBlockEnd { index, text } => {
                let seen = self.block_bytes.get(index).copied().unwrap_or(0);
                self.bytes += text.len().saturating_sub(seen);
                self.block_bytes.insert(*index, text.len());
            }
            Chunk::Other(json) | Chunk::ToolCall(json) | Chunk::Finish(json) => {
                self.bytes += json.len()
            }
        }
        if self.bytes > max_response_bytes {
            return Err("Timeline response exceeded maxResponseBytes".into());
        }
        match chunk {
            Chunk::ToolCall(_) => Err("Timeline summaries cannot call tools".into()),
            Chunk::Finish(_) => {
                self.finished = true;
                Ok(())
            }
            _ => Ok(()),
        }
    }

    pub fn finished(&self) -> bool {
        self.finished
    }
}

pub const NOT_FINISHED: &str = "Timeline summary did not finish normally";
pub const REPAIR_FAILED: &str = "The report did not meet the summary writing rules.";
