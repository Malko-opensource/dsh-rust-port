//! `@deepseek-ai/dsh-compaction-basic` (packages/compaction/compaction-basic):
//! the `compaction` engine: config resolution (`config.ts`), range selection
//! and the surface-replacement transaction (`region.ts`), the LLM summarizer
//! (`summarizer.ts`), the answered-route projection and the automatic
//! step-pressure listener (`index.ts`).
//!
//! `agent/request-error` (context-overflow recovery) and
//! `agent.runMaintenance` are not exposed by the Rust host: overflow
//! recovery is not installed, and manual compaction requires an idle agent
//! with no open turn instead of holding a maintenance lease.
use super::compaction::{
    compact_checkpoint_source, tool_pairing_balanced_after, tool_pairing_balanced_before,
    CompactionError, CompactionResult, CompactionSummaryError, ManualCode,
};
use super::interim_host::{
    request_header, session_of, AgentOptions, AgentStatusTracker, SessionHandle, SessionSurface, SurfaceOp,
};
use super::token_meter::{estimate_message, measure_events, TokenMeasurement, TokenSurfaceNode};
use super::repeat_tool_reminder::{instance_of, js_stringify};
use super::tool_result_pruner::ToolResultPruner;
use super::{js_trim, text_block, user_message};
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::events::Next;
use crate::plugin_host::registries::agents::{
    AgentDisposed, AgentPreStep, AgentRequestError, AgentStatus, PreStep, PreStepDecision,
    PreStepNext, RequestError, RequestErrorAction,
};
use crate::plugin_host::registries::llm::{GenerateOptions, Llm};
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

// ---------------------------------------------------------------- config.ts

const DEFAULT_THRESHOLD_RATIO: f64 = 0.8;
const DEFAULT_RETAIN_RATIO: f64 = 0.16;
const POLICY_KEYS: [&str; 9] = [
    "thresholdRatio",
    "headroomTokens",
    "retainRatio",
    "retainTokens",
    "summarizationProvider",
    "summarizationModel",
    "maxTokens",
    "compactionRetries",
    "maxOverflowRetries",
];

/// `ResolvedRetention`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Retention {
    Ratio(f64),
    Tokens(f64),
}

/// A `ModelCompactPolicyConfig` after validation (fields as configured).
#[derive(Clone, Debug, PartialEq)]
pub struct ModelPolicy {
    pub provider: String,
    pub model: String,
    pub fields: Map<String, Value>,
}

/// `ResolvedConfig`.
#[derive(Clone, Debug, PartialEq)]
pub struct ResolvedConfig {
    pub threshold_ratio: f64,
    pub headroom_tokens: f64,
    pub retention: Retention,
    pub summarization_provider: String,
    pub summarization_model: String,
    pub max_tokens: f64,
    pub compaction_retries: f64,
    pub max_overflow_retries: f64,
    pub model_policies: Vec<ModelPolicy>,
    pub auto: bool,
}

/// `ResolvedTargetPolicy`.
#[derive(Clone, Debug, PartialEq)]
pub struct TargetPolicy {
    pub provider: String,
    pub model: String,
    pub threshold_ratio: f64,
    pub headroom_tokens: f64,
    pub retention: Retention,
    pub summarization_provider: String,
    pub summarization_model: String,
    pub max_tokens: f64,
    pub compaction_retries: f64,
    pub max_overflow_retries: f64,
}

/// `ResolvedCompactSpec` (the fields the engine reads).
#[derive(Clone, Debug, PartialEq)]
pub struct CompactSpec {
    pub context_window: f64,
    pub threshold_tokens: f64,
    pub retain_tokens: f64,
    pub compaction_retries: f64,
}

/// `TargetPressureConfigError`.
#[derive(Clone, Debug, PartialEq)]
pub struct TargetPressureConfigError {
    pub target_key: String,
    pub message: String,
}

fn js_string(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => super::js_number(number.as_f64().unwrap_or(f64::NAN)),
        Value::Null => "null".into(),
        Value::Bool(flag) => flag.to_string(),
        Value::Array(items) => items.iter().map(js_string).collect::<Vec<_>>().join(","),
        Value::Object(_) => "[object Object]".into(),
    }
}

fn num(value: f64) -> String {
    super::js_number(value)
}

fn is_integer(value: &Value) -> Option<f64> {
    let number = value.as_f64()?;
    (number.is_finite() && number.fract() == 0.0).then_some(number)
}

fn assert_positive_integer(name: &str, value: &Value) -> Result<f64, String> {
    match is_integer(value) {
        Some(number) if number > 0.0 => Ok(number),
        _ => Err(format!("{name} ({}) must be a positive integer", js_string(value))),
    }
}

fn assert_non_negative_integer(name: &str, value: &Value) -> Result<f64, String> {
    match is_integer(value) {
        Some(number) if number >= 0.0 => Ok(number),
        _ => Err(format!("{name} ({}) must be a non-negative integer", js_string(value))),
    }
}

fn assert_ratio(name: &str, value: &Value) -> Result<f64, String> {
    match value.as_f64() {
        Some(number) if number.is_finite() && number > 0.0 && number <= 1.0 => Ok(number),
        _ => Err(format!("{name} ({}) must be a number in (0, 1]", js_string(value))),
    }
}

fn validate_keys(config: &Map<String, Value>, allowed: &[&str], name: &str) -> Result<(), String> {
    for key in config.keys() {
        if !allowed.contains(&key.as_str()) {
            return Err(format!("{name}: unknown key \"{key}\""));
        }
    }
    Ok(())
}

fn validate_policy(config: &Map<String, Value>, name: &str) -> Result<(), String> {
    let get = |key: &str| config.get(key).filter(|value| !value.is_null());
    if let Some(value) = get("thresholdRatio") {
        assert_ratio(&format!("{name}.thresholdRatio"), value)?;
    }
    if let Some(value) = get("headroomTokens") {
        assert_non_negative_integer(&format!("{name}.headroomTokens"), value)?;
    }
    if let Some(value) = get("retainRatio") {
        assert_ratio(&format!("{name}.retainRatio"), value)?;
    }
    if let Some(value) = get("retainTokens") {
        assert_non_negative_integer(&format!("{name}.retainTokens"), value)?;
    }
    if get("retainRatio").is_some() && get("retainTokens").is_some() {
        return Err(format!("{name}: retainRatio and retainTokens are mutually exclusive"));
    }
    if let Some(value) = get("maxTokens") {
        assert_positive_integer(&format!("{name}.maxTokens"), value)?;
    }
    if let Some(value) = get("compactionRetries") {
        assert_non_negative_integer(&format!("{name}.compactionRetries"), value)?;
    }
    if let Some(value) = get("maxOverflowRetries") {
        assert_non_negative_integer(&format!("{name}.maxOverflowRetries"), value)?;
    }
    let provider = get("summarizationProvider");
    let model = get("summarizationModel");
    if provider.is_some_and(|value| !value.is_string()) {
        return Err(format!("{name}.summarizationProvider must be a string"));
    }
    if model.is_some_and(|value| !value.is_string()) {
        return Err(format!("{name}.summarizationModel must be a string"));
    }
    match (provider.and_then(Value::as_str), model.and_then(Value::as_str)) {
        (None, None) => Ok(()),
        (Some(provider), Some(model)) if provider.is_empty() == model.is_empty() => Ok(()),
        _ => Err(format!(
            "{name}: summarizationProvider and summarizationModel must be set together as an empty or non-empty pair"
        )),
    }
}

fn resolve_retention(config: &Map<String, Value>, fallback: Retention) -> Retention {
    if let Some(tokens) = config.get("retainTokens").and_then(Value::as_f64) {
        return Retention::Tokens(tokens);
    }
    if let Some(ratio) = config.get("retainRatio").and_then(Value::as_f64) {
        return Retention::Ratio(ratio);
    }
    fallback
}

fn validate_ratio_retention(threshold: f64, retention: Retention, name: &str) -> Result<(), String> {
    if let Retention::Ratio(ratio) = retention {
        if ratio >= threshold {
            return Err(format!(
                "{name}: retainRatio ({}) must be less than the resolved thresholdRatio ({})",
                num(ratio),
                num(threshold)
            ));
        }
    }
    Ok(())
}

/// `resolveConfig(config)`.
pub fn resolve_config(config: &Value) -> Result<ResolvedConfig, String> {
    let empty = Map::new();
    let config = match config {
        Value::Null => &empty,
        Value::Object(map) => map,
        _ => return Err("BasicCompactionConfig must be an object".into()),
    };
    let mut allowed: Vec<&str> = POLICY_KEYS.to_vec();
    allowed.extend(["modelPolicies", "auto"]);
    validate_keys(config, &allowed, "BasicCompactionConfig")?;
    validate_policy(config, "BasicCompactionConfig")?;
    let auto = match config.get("auto") {
        None | Some(Value::Null) => true,
        Some(Value::Bool(flag)) => *flag,
        Some(_) => return Err("BasicCompactionConfig: auto must be a boolean".into()),
    };
    let number = |key: &str| config.get(key).and_then(Value::as_f64);
    let headroom_tokens = number("headroomTokens").unwrap_or(65_536.0);
    let max_tokens = number("maxTokens").unwrap_or(headroom_tokens);
    assert_positive_integer(
        "BasicCompactionConfig.maxTokens (explicit or from headroomTokens)",
        &json!(max_tokens),
    )?;
    let threshold_ratio = number("thresholdRatio").unwrap_or(DEFAULT_THRESHOLD_RATIO);
    let retention = resolve_retention(config, Retention::Ratio(DEFAULT_RETAIN_RATIO));
    validate_ratio_retention(threshold_ratio, retention, "BasicCompactionConfig")?;
    let mut model_policies = Vec::new();
    match config.get("modelPolicies") {
        None | Some(Value::Null) => {}
        Some(Value::Array(items)) => {
            let mut seen = HashSet::new();
            for (index, source) in items.iter().enumerate() {
                let name = format!("BasicCompactionConfig: modelPolicies[{index}]");
                let record = source
                    .as_object()
                    .ok_or_else(|| format!("{name} must be an object"))?;
                let mut keys = vec!["provider", "model"];
                keys.extend(POLICY_KEYS);
                validate_keys(record, &keys, &name)?;
                let text = |key: &str| {
                    record
                        .get(key)
                        .and_then(Value::as_str)
                        .filter(|text| !text.is_empty())
                        .map(str::to_owned)
                        .ok_or_else(|| format!("{name}.{key} must be a non-empty string"))
                };
                let provider = text("provider")?;
                let model = text("model")?;
                validate_policy(record, &name)?;
                if !seen.insert(format!("{provider}\u{0}{model}")) {
                    return Err(format!(
                        "BasicCompactionConfig: duplicate model policy for {provider}/{model}"
                    ));
                }
                let mut fields = record.clone();
                fields.remove("provider");
                fields.remove("model");
                model_policies.push(ModelPolicy {
                    provider,
                    model,
                    fields,
                });
            }
        }
        Some(_) => return Err("BasicCompactionConfig: modelPolicies must be an array".into()),
    }
    for (index, policy) in model_policies.iter_mut().enumerate() {
        if !policy.fields.contains_key("maxTokens") && !config.contains_key("maxTokens") {
            if let Some(headroom) = policy.fields.get("headroomTokens").cloned() {
                policy.fields.insert("maxTokens".into(), headroom);
            }
        }
        let max = policy
            .fields
            .get("maxTokens")
            .cloned()
            .unwrap_or(json!(max_tokens));
        assert_positive_integer(
            &format!("BasicCompactionConfig: modelPolicies[{index}].maxTokens (explicit or from headroomTokens)"),
            &max,
        )?;
        validate_ratio_retention(
            policy
                .fields
                .get("thresholdRatio")
                .and_then(Value::as_f64)
                .unwrap_or(threshold_ratio),
            resolve_retention(&policy.fields, retention),
            &format!("BasicCompactionConfig: modelPolicies[{index}]"),
        )?;
    }
    let text = |key: &str| {
        config
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned()
    };
    Ok(ResolvedConfig {
        threshold_ratio,
        headroom_tokens,
        retention,
        summarization_provider: text("summarizationProvider"),
        summarization_model: text("summarizationModel"),
        max_tokens,
        compaction_retries: number("compactionRetries").unwrap_or(1.0),
        max_overflow_retries: number("maxOverflowRetries").unwrap_or(1.0),
        model_policies,
        auto,
    })
}

/// `resolveTargetPolicy(config, target)`.
pub fn resolve_target_policy(config: &ResolvedConfig, provider: &str, model: &str) -> TargetPolicy {
    let empty = Map::new();
    let fields = config
        .model_policies
        .iter()
        .find(|policy| policy.provider == provider && policy.model == model)
        .map_or(&empty, |policy| &policy.fields);
    let number = |key: &str, fallback: f64| fields.get(key).and_then(Value::as_f64).unwrap_or(fallback);
    let text = |key: &str, fallback: &str| {
        fields
            .get(key)
            .and_then(Value::as_str)
            .unwrap_or(fallback)
            .to_owned()
    };
    TargetPolicy {
        provider: provider.into(),
        model: model.into(),
        threshold_ratio: number("thresholdRatio", config.threshold_ratio),
        headroom_tokens: number("headroomTokens", config.headroom_tokens),
        retention: resolve_retention(fields, config.retention),
        summarization_provider: text("summarizationProvider", &config.summarization_provider),
        summarization_model: text("summarizationModel", &config.summarization_model),
        max_tokens: number("maxTokens", config.max_tokens),
        compaction_retries: number("compactionRetries", config.compaction_retries),
        max_overflow_retries: number("maxOverflowRetries", config.max_overflow_retries),
    }
}

/// `resolveCompactSpec(policy, contextWindow, reservedCompletionTokens)`.
pub fn resolve_compact_spec(
    policy: &TargetPolicy,
    context_window: f64,
    reserved: f64,
) -> Result<CompactSpec, TargetPressureConfigError> {
    let target_key = format!("{}/{}", policy.provider, policy.model);
    let fail = |message: String| TargetPressureConfigError {
        target_key: target_key.clone(),
        message,
    };
    if context_window.fract() != 0.0 || !context_window.is_finite() || context_window <= 0.0 {
        return Err(fail(format!(
            "BasicCompactionConfig: contextWindow ({}) must be a positive integer",
            num(context_window)
        )));
    }
    if reserved.fract() != 0.0 || !reserved.is_finite() || reserved < 0.0 {
        return Err(fail(format!(
            "BasicCompactionConfig: reservedCompletionTokens ({}) must be a non-negative integer",
            num(reserved)
        )));
    }
    let message_budget = context_window - reserved;
    if message_budget <= 0.0 {
        return Err(fail(format!(
            "compaction-basic: {target_key} reserves {} completion tokens of its {}-token context window, leaving no message budget; configure the adapter model's contextWindow above the effective request maxTokens",
            num(reserved),
            num(context_window)
        )));
    }
    let pressure_budget = message_budget - policy.headroom_tokens;
    if pressure_budget <= 0.0 {
        return Err(fail(format!(
            "compaction-basic: {target_key} reserves {} completion tokens and {} headroom tokens of its {}-token context window, leaving no pressure budget; reduce the effective request maxTokens or compaction headroomTokens, or configure a larger adapter model contextWindow",
            num(reserved),
            num(policy.headroom_tokens),
            num(context_window)
        )));
    }
    let threshold_tokens = (context_window * policy.threshold_ratio)
        .min(pressure_budget)
        .floor();
    let retain_tokens = match policy.retention {
        Retention::Tokens(tokens) => tokens,
        Retention::Ratio(ratio) => (message_budget * ratio).floor(),
    };
    if retain_tokens >= threshold_tokens {
        return Err(fail(format!(
            "BasicCompactionConfig: {}/{} retainTokens ({}) must be less than threshold tokens {}",
            policy.provider,
            policy.model,
            num(retain_tokens),
            num(threshold_tokens)
        )));
    }
    Ok(CompactSpec {
        context_window,
        threshold_tokens,
        retain_tokens,
        compaction_retries: policy.compaction_retries,
    })
}

// ------------------------------------------------------------- summarizer.ts

const SUMMARY_OPEN_TAG: &str = "<compacted-summary>";
const SUMMARY_CLOSE_TAG: &str = "</compacted-summary>";

/// `COMPACTION_INSTRUCTION`.
pub fn compaction_instruction() -> String {
    [
        "You are now acting as a compaction engine for this AI coding assistant. Condense the conversation ABOVE into a structured checkpoint that lets another model resume the work with no loss of essential context.",
        "",
        "Output EXACTLY the Markdown structure below: keep every section, in order. Use terse bullets, not prose paragraphs. Write \"(none)\" for an empty section — never drop a section.",
        "",
        "## Primary Request and Intent",
        "- [the user's original and evolving goals; quote verbatim where the exact wording matters]",
        "",
        "## Key Technical Concepts",
        "- [technologies, frameworks, patterns, and conventions in play]",
        "",
        "## Files and Code",
        "- [exact path: why it matters, key changes or snippets]",
        "",
        "## Errors and Fixes",
        "- [error: how it was resolved, plus any related user feedback]",
        "",
        "## Pending Jobs",
        "- [explicitly requested work not yet completed]",
        "",
        "## Current Work",
        "- [precisely what was in progress at this checkpoint]",
        "",
        "## Next Step",
        "- [the single next action, directly in line with the most recent request, or \"(none)\"]",
        "",
        "## Critical Context",
        "- [decisions and their rationale, constraints, user preferences, open questions, data needed to continue]",
        "",
        "Rules:",
        "- Write concise English engineering prose. Preserve exact file paths, commands, error strings, identifiers, numeric values, function signatures, and syntax fragments.",
        "- Capture user feedback and explicit instructions faithfully, especially corrections.",
        "- Do NOT mention this summarization request or that the context was compacted.",
        "- Output only the checkpoint text: do not call any tool or take any other action.",
        &format!("- If the conversation already contains a {SUMMARY_OPEN_TAG} block, it is a PRIOR checkpoint. Do not copy it forward verbatim: preserve still-true facts, drop stale ones, and merge newer information into a single consolidated summary under the same structure."),
    ]
    .join("\n")
}

const CHECKPOINT_PREAMBLE: &str = "This is an automatically generated checkpoint condensing an earlier span of the conversation to free up context. Treat the captured context as established background and build on it without restating it. Continue the task directly from the messages that follow, without acknowledging this checkpoint.";

/// `frameSummary(summary)`.
pub fn frame_summary(summary: &[Value]) -> Vec<Value> {
    let mut out = vec![text_block(format!("{CHECKPOINT_PREAMBLE}\n\n{SUMMARY_OPEN_TAG}"))];
    out.extend(summary.iter().cloned());
    out.push(text_block(SUMMARY_CLOSE_TAG));
    out
}

/// `SummarizationInput`.
#[derive(Clone, Debug, PartialEq)]
pub struct SummarizationInput {
    pub tools: Option<Value>,
    pub messages: Vec<Value>,
}

/// `SummaryResult` of an LLM stream call.
#[derive(Clone, Debug, PartialEq)]
pub struct SummaryResult {
    pub summary: Vec<Value>,
    pub raw_output: Vec<Value>,
    pub provider: String,
    pub model: String,
    pub max_tokens: f64,
    pub usage: Option<Value>,
}

/// The summarization request body (`GenerateOptions` as serialized).
pub fn summary_request(
    input: &SummarizationInput,
    tool_history: Value,
    provider: &str,
    model: &str,
    max_tokens: f64,
    session_id: &str,
) -> Value {
    let mut messages = input.messages.clone();
    messages.push(json!({"role": "user", "content": [text_block(compaction_instruction())]}));
    let mut body = Map::new();
    body.insert("provider".into(), provider.into());
    body.insert("model".into(), model.into());
    body.insert("messages".into(), Value::Array(messages));
    body.insert("toolHistory".into(), tool_history);
    if let Some(tools) = &input.tools {
        body.insert("tools".into(), tools.clone());
    }
    body.insert("maxTokens".into(), json!(max_tokens as u64));
    body.insert("sessionId".into(), session_id.into());
    body.insert("purpose".into(), "compaction".into());
    Value::Object(body)
}

/// `session.toolHistory()` (core/session/src/tool-history.ts
/// `ToolHistoryProjection`) folded over the whole log.
pub fn tool_history(events: &[Value]) -> Result<Value, String> {
    let mut headers: std::collections::HashMap<u64, Vec<Value>> = Default::default();
    let mut declared: Vec<(String, Value)> = Vec::new();
    let mut active: Vec<Value> = Vec::new();
    let mut available: HashSet<String> = HashSet::new();
    let mut baseline: Option<u64> = None;
    let mut tools: Vec<Value> = Vec::new();
    let mut updates: Vec<Value> = Vec::new();
    let name_of = |tool: &Value| tool["name"].as_str().unwrap_or_default().to_owned();
    for event in events {
        let seq = event["seq"].as_u64().unwrap_or_default();
        let data = &event["data"];
        match event["type"].as_str().unwrap_or_default() {
            "request/header" => {
                let declared_now = data["header"]["tools"].as_array().cloned().unwrap_or_default();
                headers.insert(seq, declared_now.clone());
                let redeclared = declared_now.iter().any(|tool| {
                    declared
                        .iter()
                        .any(|(name, before)| *name == name_of(tool) && js_stringify(before) != js_stringify(tool))
                });
                if baseline.is_none()
                    || data["reason"] == "series"
                    || data["startsSeries"].as_bool().unwrap_or(false)
                    || redeclared
                {
                    baseline = Some(seq);
                    declared = declared_now.iter().map(|tool| (name_of(tool), tool.clone())).collect();
                    tools = declared_now.clone();
                    updates.clear();
                    available = declared_now.iter().map(name_of).collect();
                }
                active = declared_now;
            }
            "developer/message" => {
                let message = &data["message"];
                let definitions = data["headerSeq"].as_u64().and_then(|seq| headers.get(&seq));
                let content = message["content"].as_array().map_or(&[][..], Vec::as_slice);
                let mut additions = Vec::new();
                for block in content.iter().filter(|block| block["type"] == "tool-addition") {
                    let name = block["toolName"].as_str().unwrap_or_default();
                    let tool = definitions
                        .and_then(|tools| tools.iter().find(|tool| tool["name"] == name))
                        .ok_or_else(|| format!("tool history: missing definition for {name}"))?;
                    additions.push(tool.clone());
                }
                for tool in &additions {
                    let name = name_of(tool);
                    match declared.iter_mut().find(|(known, _)| *known == name) {
                        Some(entry) => entry.1 = tool.clone(),
                        None => declared.push((name, tool.clone())),
                    }
                }
                for block in content {
                    let name = block["toolName"].as_str().unwrap_or_default().to_owned();
                    if block["type"] == "tool-addition" {
                        available.insert(name);
                    } else if block["type"] == "tool-removal" {
                        available.remove(&name);
                    }
                }
                updates.push(json!({"messageId": message["id"], "additions": additions}));
            }
            _ => {}
        }
    }
    if active.len() != available.len() || active.iter().any(|tool| !available.contains(&name_of(tool))) {
        return Ok(json!({"tools": active, "updates": []}));
    }
    Ok(json!({"tools": tools, "updates": updates}))
}

/// Assemble one summarizer stream (`BlockAssembler` + `finishError` + `summaryText`).
pub fn assemble_summary(chunks: &[Value]) -> Result<(Vec<Value>, Vec<Value>, Option<Value>), CompactionError> {
    let mut assembler = super::assembler::BlockAssembler::default();
    for chunk in chunks {
        assembler.push(chunk).map_err(CompactionError::plain)?;
    }
    summary_of(&assembler)
}

/// The summary of a fully pushed stream (`finishError` + `summaryText`).
fn summary_of(
    assembler: &super::assembler::BlockAssembler,
) -> Result<(Vec<Value>, Vec<Value>, Option<Value>), CompactionError> {
    let usage = assembler.usage();
    let finish = assembler.finish();
    match finish["kind"].as_str().unwrap_or_default() {
        "error" | "aborted" => {
            let failure = finish["failure"].clone();
            let mut error = CompactionError::plain(failure["message"].as_str().unwrap_or_default());
            error.code = failure["code"].as_str().map(str::to_owned);
            error.failure = Some(failure);
            return Err(error);
        }
        "max-tokens" => {
            let mut error = CompactionError::plain(
                "summarization truncated at the token cap (incomplete checkpoint)",
            );
            error.code = Some("MAX_TOKENS".into());
            return Err(error);
        }
        _ => {}
    }
    let raw = assembler.blocks().map_err(CompactionError::plain)?;
    if raw.iter().any(|block| block["type"] == "image") {
        let mut error = CompactionError::plain("compaction summary cannot contain image output");
        error.code = Some("UNSUPPORTED_CONTENT".into());
        return Err(error);
    }
    let summary: Vec<Value> = raw.iter().filter(|block| block["type"] == "text").cloned().collect();
    if !summary
        .iter()
        .any(|block| !js_trim(block["text"].as_str().unwrap_or_default()).is_empty())
    {
        return Err(CompactionError::plain("summarization produced no text summary content"));
    }
    Ok((summary, raw, usage))
}

// ----------------------------------------------------------------- region.ts

/// The Session state a compaction reads: the event log and its surface.
pub struct SessionView {
    pub events: Vec<Value>,
    pub surface: SessionSurface,
}

impl SessionView {
    pub fn of(session: &dyn SessionHandle) -> Result<Self, String> {
        let events = session.events()?;
        let surface = SessionSurface::of_events(&events)?;
        Ok(Self { events, surface })
    }
    fn event(&self, seq: u64) -> Option<&Value> {
        self.events.iter().find(|event| event["seq"].as_u64() == Some(seq))
    }
    fn system_head(&self, seq: u64) -> bool {
        self.event(seq).is_some_and(|event| event["type"] == "system/message")
    }
}

/// `selectCompactableRange(session, measurement, retainTokens)`.
pub fn select_compactable_range(
    view: &SessionView,
    measurement: &TokenMeasurement,
    retain_tokens: f64,
) -> Result<Option<(u64, u64)>, String> {
    let priced = &measurement.nodes;
    if priced.is_empty() {
        return Ok(None);
    }
    let nodes = &view.surface.nodes;
    if nodes.len() != priced.len() || nodes.iter().zip(priced).any(|(seq, node)| *seq != node.seq) {
        return Err("compaction: token-meter surface does not match the current session surface".into());
    }
    let first_idx = usize::from(view.system_head(nodes[0]));
    let mut accumulated = 0.0;
    let mut keep_from = priced.len();
    for index in (0..priced.len()).rev() {
        accumulated += priced[index].tokens as f64;
        keep_from = index;
        if accumulated >= retain_tokens {
            break;
        }
    }
    if keep_from <= first_idx {
        return Ok(None);
    }
    while keep_from > first_idx {
        if tool_pairing_balanced_before(&view.events, nodes, nodes[keep_from])? {
            break;
        }
        keep_from -= 1;
    }
    if keep_from <= first_idx {
        return Ok(None);
    }
    Ok(Some((nodes[first_idx], nodes[keep_from - 1])))
}

/// `CompactionEntryState`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EntryState {
    pub open_turn: Option<u64>,
    pub unmatched_start: Option<u64>,
    pub latest_end_seed: Option<u64>,
}

/// `inspectCompactionEntryState(session)`.
pub fn inspect_entry_state(events: &[Value]) -> EntryState {
    let mut state = EntryState::default();
    let (mut turn_known, mut compaction_known) = (false, false);
    for event in events.iter().rev() {
        let seq = event["seq"].as_u64();
        let kind = event["type"].as_str().unwrap_or_default();
        if state.latest_end_seed.is_none() && kind == "session/end-seed" {
            state.latest_end_seed = seq;
        }
        if !compaction_known {
            if kind == "compaction/start" {
                state.unmatched_start = seq;
                compaction_known = true;
            } else if kind == "compaction/end" {
                compaction_known = true;
            }
        }
        if !turn_known {
            if kind == "turn/start" {
                state.open_turn = event["data"]["turn"].as_u64();
                turn_known = true;
            } else if kind == "turn/end" {
                turn_known = true;
            }
        }
        if turn_known && compaction_known && state.latest_end_seed.is_some() {
            break;
        }
    }
    state
}

fn assert_inactive(state: &EntryState, stage: &str) -> Result<(), CompactionError> {
    match (state.unmatched_start, state.latest_end_seed) {
        (None, _) => Ok(()),
        (Some(start), Some(seed)) if seed > start => Ok(()),
        _ => Err(CompactionError::manual(
            ManualCode::Busy,
            format!("{stage}: compaction already in progress; the session compaction lock is already active"),
            None,
        )),
    }
}

/// `assertNoActiveCompaction(session, stage)`.
pub fn assert_no_active_compaction(events: &[Value], stage: &str) -> Result<(), CompactionError> {
    assert_inactive(&inspect_entry_state(events), stage)
}

#[derive(Clone, Debug, PartialEq)]
struct Selection {
    start: u64,
    end: u64,
    start_idx: usize,
    end_idx: usize,
    shadowed: Vec<u64>,
}

fn validate_surface_region(view: &SessionView, start: u64, end: u64) -> Result<Selection, String> {
    let nodes = &view.surface.nodes;
    let start_idx = nodes
        .iter()
        .position(|seq| *seq == start)
        .ok_or_else(|| format!("compactRegion: start seq {start} not found in surface"))?;
    let end_idx = nodes
        .iter()
        .position(|seq| *seq == end)
        .ok_or_else(|| format!("compactRegion: end seq {end} not found in surface"))?;
    if start_idx > end_idx {
        return Err(format!(
            "compactRegion: start seq {start} (position {start_idx}) is after end seq {end} (position {end_idx}) on the surface"
        ));
    }
    if start_idx == 0 && view.system_head(nodes[0]) {
        return Err("compactRegion: the selected range includes the protected initial system message".into());
    }
    if !tool_pairing_balanced_before(&view.events, nodes, nodes[start_idx])? {
        return Err(format!(
            "compactRegion: start seq {start} is not a balanced boundary (would split a step's tool-call/result pair)"
        ));
    }
    if !tool_pairing_balanced_after(&view.events, nodes, nodes[end_idx])? {
        return Err(format!(
            "compactRegion: end seq {end} is not a balanced boundary (would split a step, or the step is still open)"
        ));
    }
    Ok(Selection {
        start,
        end,
        start_idx,
        end_idx,
        shadowed: nodes[start_idx..=end_idx].to_vec(),
    })
}

/// `buildSummarizationInput(session, shadowedSeqs)`.
pub fn build_summarization_input(view: &SessionView, shadowed: &[u64]) -> SummarizationInput {
    let header = request_header(&view.events);
    let mut messages = Vec::new();
    if let Some(head) = view.surface.nodes.first() {
        if view.system_head(*head) {
            if let Some(message) = view.surface.message(*head) {
                messages.push(message.clone());
            }
        }
    }
    messages.extend(shadowed.iter().filter_map(|seq| view.surface.message(*seq).cloned()));
    SummarizationInput {
        tools: header.and_then(|header| header.get("tools").cloned()),
        messages,
    }
}

struct Prepared {
    selection: Selection,
    measurement: TokenMeasurement,
    selected_nodes: Vec<TokenSurfaceNode>,
    shadowed_token_count: u64,
    shadowed_route_token_count: u64,
    input: SummarizationInput,
}

fn prepare(view: &SessionView, selection: Selection) -> Result<Prepared, CompactionError> {
    let measurement = measure_events(&view.events, None)?;
    let selected: Vec<TokenSurfaceNode> = measurement
        .nodes
        .get(selection.start_idx..=selection.end_idx)
        .map(<[TokenSurfaceNode]>::to_vec)
        .unwrap_or_default();
    if selected.len() != selection.shadowed.len()
        || selected.iter().zip(&selection.shadowed).any(|(node, seq)| node.seq != *seq)
    {
        return Err(CompactionError::surface_changed(
            "compaction: selected surface changed before summarization began",
        ));
    }
    Ok(Prepared {
        shadowed_token_count: selected.iter().map(|node| node.heuristic_tokens).sum(),
        shadowed_route_token_count: selected.iter().map(|node| node.tokens).sum(),
        input: build_summarization_input(view, &selection.shadowed),
        selection,
        measurement,
        selected_nodes: selected,
    })
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Stability {
    WholeSurface,
    SelectedSpan,
}

fn assert_stable(view: &SessionView, prepared: &Prepared, stability: Stability) -> Result<(), CompactionError> {
    match stability {
        Stability::WholeSurface => {
            let current = measure_events(&view.events, None)?;
            if current.nodes != prepared.measurement.nodes {
                return Err(CompactionError::surface_changed(
                    "compaction: session surface changed during summarization",
                ));
            }
        }
        Stability::SelectedSpan => {
            let current = validate_surface_region(view, prepared.selection.start, prepared.selection.end)
                .map_err(|cause| {
                    let mut error = CompactionError::surface_changed(
                        "compaction: the selected span is no longer a valid replacement target",
                    );
                    error.causes.push(cause);
                    error
                })?;
            if current.shadowed != prepared.selection.shadowed {
                return Err(CompactionError::surface_changed(
                    "compaction: the selected span changed during summarization",
                ));
            }
            let measured = measure_events(&view.events, None)?;
            let measured = measured.nodes.get(current.start_idx..=current.end_idx).unwrap_or_default();
            if measured != prepared.selected_nodes.as_slice() {
                return Err(CompactionError::surface_changed(
                    "compaction: the selected span was rewritten during summarization",
                ));
            }
        }
    }
    Ok(())
}

fn aborted(signal: Option<&Signal>) -> bool {
    signal.is_some_and(|signal| *signal.borrow())
}

fn abort_error() -> CompactionError {
    let mut error = CompactionError::plain("This operation was aborted");
    error.code = Some("ABORT_ERR".into());
    error
}

/// The `compaction/start` of one transaction; closes it with the abort
/// error when the transaction is dropped (or unwinds) before reaching either
/// close. Built before the start is appended, so a start whose publication
/// panics is closed too; it closes only a start that is in the log and
/// still open.
struct CloseGuard {
    ctx: Context,
    session: Arc<dyn SessionHandle>,
    lifecycle: Value,
    closing: AtomicBool,
}

impl CloseGuard {
    /// Whether this transaction's start is logged without an end.
    fn open(&self) -> Result<bool, String> {
        let id = &self.lifecycle["compactionId"];
        let mut open = false;
        for event in self.session.events()? {
            if event["data"]["compactionId"] != *id {
                continue;
            }
            match event["type"].as_str() {
                Some("compaction/start") => open = true,
                Some("compaction/end") => open = false,
                _ => {}
            }
        }
        Ok(open)
    }
}

impl Drop for CloseGuard {
    fn drop(&mut self) {
        if self.closing.swap(true, Ordering::SeqCst) {
            return;
        }
        let outcome = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if !self.open()? {
                return Ok(());
            }
            let mut data = self.lifecycle.clone();
            data["error"] = error_chain(&abort_error()).into();
            self.session.append("compaction/end", data, None, SurfaceOp::None).map(drop)
        }));
        let failure = match outcome {
            Ok(Ok(())) => return,
            Ok(Err(error)) => error,
            Err(_) => "a session/event listener panicked".into(),
        };
        self.ctx.warn(format!(
            "compaction {}: could not close the interrupted transaction: {failure}",
            self.lifecycle["compactionId"].as_str().unwrap_or_default()
        ));
    }
}

/// `errorChain(error)`.
pub fn error_chain(error: &CompactionError) -> String {
    let mut text = error.message.clone();
    let mut previous = error.message.clone();
    for cause in &error.causes {
        if *cause != previous && !cause.is_empty() {
            text.push_str(": ");
            text.push_str(cause);
        }
        previous = cause.clone();
    }
    text
}

/// Options of one compaction transaction.
pub struct TransactionOptions {
    /// `owner: null` (manual) when false; `'current-turn'` when true.
    pub current_turn: bool,
    stability: Stability,
    pub source_command_id: Option<String>,
    pub flush: bool,
}

/// The engine's region dependencies (`RegionDependencies`).
pub struct Engine {
    ctx: Context,
    pub config: ResolvedConfig,
    warned: Mutex<HashSet<String>>,
    options: AgentOptions,
    /// Overflow recoveries per agent instance in the current sequence
    /// (`overflowRetries`, a `WeakMap<Agent, number>`).
    overflow_retries: Mutex<std::collections::HashMap<(String, usize), f64>>,
}

/// `CONTEXT_WINDOW_EXCEEDED_CODE`.
pub const CONTEXT_WINDOW_EXCEEDED_CODE: &str = "CONTEXT_WINDOW_EXCEEDED";

fn route_of(config: &Value) -> Option<(String, String)> {
    let provider = config["provider"].as_str().filter(|text| !text.is_empty())?;
    let model = config["model"].as_str().filter(|text| !text.is_empty())?;
    Some((provider.to_owned(), model.to_owned()))
}

/// The `compactionAnsweredRoute` projection over a log.
pub fn answered_route(events: &[Value]) -> Option<(String, String)> {
    events
        .iter()
        .rev()
        .find(|event| event["type"] == "assistant/message")
        .and_then(|event| {
            let source = &event["data"]["message"]["source"];
            Some((source["provider"].as_str()?.to_owned(), source["model"].as_str()?.to_owned()))
        })
}

/// `switchedHeader(previous, selection)`.
/// `switchedHeader(previous, selection)`; `reasoning_effort` is the
/// selection's explicit effort (the Rust pre-step selection carries none).
pub fn switched_header(
    previous: Option<&Value>,
    provider: &str,
    model: &str,
    reasoning_effort: Option<&Value>,
) -> Option<Value> {
    let previous = previous?;
    route_of(&previous["config"])?;
    if previous["config"]["provider"] == provider && previous["config"]["model"] == model {
        return None;
    }
    let mut config = previous["config"].as_object().cloned().unwrap_or_default();
    config.insert("provider".into(), provider.into());
    config.insert("model".into(), model.into());
    match reasoning_effort {
        Some(effort) => {
            config.insert("reasoningEffort".into(), effort.clone());
        }
        None => {
            config.remove("reasoningEffort");
        }
    }
    if previous["adapterDefaults"]["maxTokens"] == true {
        config.remove("maxTokens");
    }
    let mut header = previous.as_object().cloned().unwrap_or_default();
    header.insert("config".into(), Value::Object(config));
    header.remove("adapterDefaults");
    Some(Value::Object(header))
}

impl Engine {
    fn llm(&self) -> Result<Arc<Llm>, CompactionError> {
        self.ctx
            .get::<Llm>("llm")
            .ok_or_else(|| CompactionError::plain("the llm service is unavailable"))
    }

    async fn summarize(
        &self,
        input: &SummarizationInput,
        view: &SessionView,
        session_id: &str,
        signal: Option<&Signal>,
    ) -> Result<SummaryResult, CompactionError> {
        // `conversationTarget`: answered route, latest header, agent options.
        let conversation = answered_route(&view.events)
            .filter(|(provider, model)| !provider.is_empty() && !model.is_empty())
            .or_else(|| request_header(&view.events).and_then(|header| route_of(&header["config"])))
            .or_else(|| self.options.route(session_id));
        let (provider_cfg, model_cfg, max_tokens) = match &conversation {
            None => (
                self.config.summarization_provider.clone(),
                self.config.summarization_model.clone(),
                self.config.max_tokens,
            ),
            Some((provider, model)) => {
                let policy = resolve_target_policy(&self.config, provider, model);
                (policy.summarization_provider, policy.summarization_model, policy.max_tokens)
            }
        };
        let (provider, model) = if !provider_cfg.is_empty() {
            (provider_cfg, model_cfg)
        } else {
            conversation.ok_or_else(|| {
                CompactionError::plain("no provider/model available for summarization: set both BasicCompactionConfig summarization fields, route one request, or set both AgentOptions fields")
            })?
        };
        let history = tool_history(&view.events).map_err(CompactionError::plain)?;
        let body = summary_request(input, history, &provider, &model, max_tokens, session_id);
        let llm = self.llm()?;
        let mut stream = llm.stream(
            &self.ctx,
            GenerateOptions {
                provider: provider.clone(),
                model: model.clone(),
                body,
                session_id: session_id.to_owned(),
                signal: signal.cloned().unwrap_or_else(crate::plugin_host::registries::never),
            },
        );
        // Pushed as they arrive: an invalid chunk fails the summarizer at
        // once, without waiting for the stream to end (summarizer.ts:161).
        let mut assembler = super::assembler::BlockAssembler::default();
        while let Some(chunk) = stream.next().await {
            assembler.push(&chunk).map_err(CompactionError::plain)?;
        }
        let (summary, raw_output, usage) = summary_of(&assembler)?;
        Ok(SummaryResult {
            summary,
            raw_output,
            provider,
            model,
            max_tokens,
            usage,
        })
    }

    fn recover(&self, agent: &AgentRef, seqs: &[u64], error: &CompactionError) -> Result<bool, CompactionError> {
        for listener in self.ctx.listeners::<CompactionSummaryError>() {
            if let Some(handled) = listener(agent, seqs, error)? {
                return Ok(handled);
            }
        }
        Ok(false)
    }

    /// `compactSurfaceRegion(dependencies, session, start, end, agent, options, signal)`.
    pub async fn compact_surface_region(
        &self,
        agent: &AgentRef,
        start: u64,
        end: u64,
        options: TransactionOptions,
        signal: Option<&Signal>,
    ) -> Result<CompactionResult, CompactionError> {
        let manual = !options.current_turn;
        if manual && aborted(signal) {
            return Err(abort_error());
        }
        let session = session_of(agent)?;
        let view = SessionView::of(&*session)?;
        let selection = validate_surface_region(&view, start, end)?;
        let entry = inspect_entry_state(&view.events);
        assert_inactive(&entry, "compaction")?;
        let owner = if manual {
            if entry.open_turn.is_some() {
                return Err(CompactionError::manual(
                    ManualCode::Busy,
                    "manual compaction: the session already has an open turn",
                    None,
                ));
            }
            None
        } else {
            Some(entry.open_turn.ok_or_else(|| {
                CompactionError::plain("compactRegion: no open turn — automatic compaction events must be enclosed in a turn")
            })?)
        };
        let compaction_id = crate::plugins::new_id();
        let mut lifecycle = Map::new();
        lifecycle.insert("compactionId".into(), compaction_id.clone().into());
        if let Some(command) = &options.source_command_id {
            lifecycle.insert("sourceCommandId".into(), command.clone().into());
        }
        lifecycle.insert("turn".into(), owner.map_or(Value::Null, Value::from));
        let lifecycle = Value::Object(lifecycle);
        // Owns the transaction through cancellation: the host drops a
        // pre-step future when Stop wins, so the error close of region.ts
        // (catch branch) runs from `Drop` before the turn closes.
        let guard = CloseGuard {
            ctx: self.ctx.clone(),
            session: session.clone(),
            lifecycle: lifecycle.clone(),
            closing: AtomicBool::new(false),
        };
        let start_seq = match session.append("compaction/start", lifecycle.clone(), None, SurfaceOp::None) {
            Ok(seq) => seq,
            Err(error) => {
                // Not committed: nothing to close (the original throws
                // before its try block).
                guard.closing.store(true, Ordering::SeqCst);
                return Err(error.into());
            }
        };
        let mut closed = false;
        let mut stage_commit = false;
        let outcome: Result<CompactionResult, CompactionError> = async {
            let view = SessionView::of(&*session)?;
            let mut prepared = prepare(&view, selection)?;
            // The live log at each attempt (`session.toolHistory()` is read
            // per call); recovery may have changed it.
            let mut current = view;
            let summary = loop {
                if aborted(signal) {
                    return Err(abort_error());
                }
                match self.summarize(&prepared.input, &current, &session.id(), signal).await {
                    Ok(summary) => break summary,
                    Err(error) => {
                        if aborted(signal) {
                            return Err(error);
                        }
                        let now = SessionView::of(&*session)?;
                        assert_stable(&now, &prepared, options.stability)?;
                        if !self.recover(agent, &prepared.selection.shadowed, &error)? {
                            return Err(error);
                        }
                        let now = SessionView::of(&*session)?;
                        let selection = validate_surface_region(&now, prepared.selection.start, prepared.selection.end)?;
                        prepared = prepare(&now, selection)?;
                        current = now;
                    }
                }
            };
            let checkpoint = user_message(
                frame_summary(&summary.summary),
                compact_checkpoint_source(&compaction_id, options.source_command_id.as_deref()),
            );
            let framed = estimate_message(&checkpoint);
            if framed >= prepared.shadowed_route_token_count {
                return Err(CompactionError::plain(format!(
                    "summary is not smaller than the shadowed content ({framed} estimated framed tokens >= {})",
                    prepared.shadowed_route_token_count
                )));
            }
            if manual && aborted(signal) {
                return Err(abort_error());
            }
            assert_stable(&SessionView::of(&*session)?, &prepared, options.stability)?;
            stage_commit = true;
            let selection = &prepared.selection;
            let mut data = Map::new();
            data.insert("compactionId".into(), compaction_id.clone().into());
            if let Some(command) = &options.source_command_id {
                data.insert("sourceCommandId".into(), command.clone().into());
            }
            data.insert("summary".into(), Value::Array(summary.summary.clone()));
            data.insert("rawOutput".into(), Value::Array(summary.raw_output.clone()));
            data.insert("llmStreamCall".into(), true.into());
            data.insert("shadowedRange".into(), json!({"start": selection.start, "end": selection.end}));
            data.insert("shadowedSeqs".into(), json!(selection.shadowed));
            data.insert("shadowedTokenCount".into(), prepared.shadowed_token_count.into());
            data.insert("provider".into(), summary.provider.clone().into());
            data.insert("model".into(), summary.model.clone().into());
            data.insert("maxTokens".into(), json!(summary.max_tokens as u64));
            if let Some(usage) = &summary.usage {
                data.insert("usage".into(), usage.clone());
            }
            let summary_seq = session.append("compaction/summary", Value::Object(data), None, SurfaceOp::None)?;
            let mut sources = vec![start_seq, summary_seq];
            sources.extend(&selection.shadowed);
            session.append(
                "user/message",
                checkpoint,
                Some(sources),
                SurfaceOp::Replace {
                    start: selection.start,
                    end: selection.end,
                },
            )?;
            guard.closing.store(true, Ordering::SeqCst);
            let end_seq = session.append("compaction/end", lifecycle.clone(), None, SurfaceOp::None)?;
            closed = true;
            Ok(CompactionResult {
                compaction_id: compaction_id.clone(),
                source_command_id: options.source_command_id.clone(),
                start_seq,
                summary_seq,
                end_seq,
                summary: summary.summary,
                shadowed_range: (selection.start, selection.end),
                shadowed_seqs: selection.shadowed.clone(),
                shadowed_token_count: prepared.shadowed_token_count,
            })
        }
        .await;
        let mut failure = None;
        let mut result = None;
        match outcome {
            Ok(value) => result = Some(value),
            Err(error) => {
                let mut commit = guard.closing.load(Ordering::SeqCst) || stage_commit;
                let mut error = error;
                if !guard.closing.swap(true, Ordering::SeqCst) {
                    let mut data = lifecycle.clone();
                    data["error"] = error_chain(&error).into();
                    match session.append("compaction/end", data, None, SurfaceOp::None) {
                        Ok(_) => closed = true,
                        Err(close) => {
                            error = CompactionError::plain(close);
                            commit = true;
                        }
                    }
                }
                failure = Some((error, commit));
            }
        }
        let mut flush_failure = None;
        if closed && options.flush {
            if let Err(error) = session.flush().await {
                flush_failure = Some(error);
            }
        }
        if manual && aborted(signal) {
            return Err(abort_error());
        }
        if let Some((error, commit)) = failure {
            if !manual {
                return Err(error);
            }
            if commit {
                return Err(CompactionError::manual(ManualCode::Commit, "manual compaction did not commit cleanly", Some(error)));
            }
            if error.surface_changed {
                return Err(CompactionError::manual(ManualCode::Changed, "the compacted history changed during manual compaction", Some(error)));
            }
            return Err(CompactionError::manual(ManualCode::Summary, "manual compaction could not produce a smaller summary", Some(error)));
        }
        if let Some(error) = flush_failure {
            return Err(CompactionError::manual(
                ManualCode::Persistence,
                "manual compaction durability checkpoint failed",
                Some(CompactionError::plain(error)),
            ));
        }
        result.ok_or_else(|| CompactionError::plain("compaction committed without a result"))
    }

    /// `compactRegion(start, end, agent, signal)`.
    pub async fn compact_region(&self, agent: &AgentRef, start: u64, end: u64, signal: Option<&Signal>) -> Result<CompactionResult, CompactionError> {
        self.compact_surface_region(
            agent,
            start,
            end,
            TransactionOptions {
                current_turn: true,
                stability: Stability::WholeSurface,
                source_command_id: None,
                flush: false,
            },
            signal,
        )
        .await
    }

    /// `compactNow(agent, signal, sourceCommandId?)`.
    pub async fn compact_now(
        &self,
        agent: &AgentRef,
        signal: &Signal,
        source_command_id: Option<String>,
    ) -> Result<Option<CompactionResult>, CompactionError> {
        if *signal.borrow() {
            return Err(abort_error());
        }
        // `agent.runMaintenance` interim: the agent must be idle.
        if AgentStatusTracker::status(agent) != "idle" {
            return Err(CompactionError::manual(
                ManualCode::Busy,
                "manual compaction requires an idle agent with no waking queued work",
                None,
            ));
        }
        let session = session_of(agent)?;
        let view = SessionView::of(&*session)?;
        let measurement = measure_events(&view.events, None)?;
        let Some((start, end)) = select_compactable_range(&view, &measurement, 0.0)? else {
            return Ok(None);
        };
        let result = self
            .compact_surface_region(
                agent,
                start,
                end,
                TransactionOptions {
                    current_turn: false,
                    stability: Stability::SelectedSpan,
                    source_command_id,
                    flush: true,
                },
                Some(signal),
            )
            .await;
        if *signal.borrow() {
            return Err(abort_error());
        }
        result.map(Some)
    }

    async fn compact_pressure(
        &self,
        agent: &AgentRef,
        header: &Value,
        signal: &Signal,
        require_below: bool,
    ) -> Result<Option<CompactionResult>, CompactionError> {
        let target = route_of(&header["config"]).unwrap_or_default();
        let policy = resolve_target_policy(&self.config, &target.0, &target.1);
        let session = session_of(agent)?;
        let mut measurement = measure_events(&session.events()?, Some(header))?;
        let pruner = self.ctx.get::<ToolResultPruner>("toolResultPruner");
        let info = self.llm()?.model_info(&target.0, &target.1)?;
        assert_no_active_compaction(&session.events()?, "automatic pressure compaction")?;
        let target_key = format!("{}/{}", target.0, target.1);
        let pressure_error = |error: TargetPressureConfigError| {
            let mut out = CompactionError::plain(error.message);
            out.code = Some(format!("TARGET_PRESSURE_CONFIG:{}", error.target_key));
            out
        };
        let Some(window) = info.context_window else {
            return Err(pressure_error(TargetPressureConfigError {
                target_key: target_key.clone(),
                message: format!(
                    "compaction-basic: no context capacity for {target_key}; configure contextWindow on that adapter model"
                ),
            }));
        };
        let reserved = header["config"]["maxTokens"]
            .as_f64()
            .or_else(|| info.defaults["maxTokens"].as_f64())
            .unwrap_or(0.0);
        let spec = resolve_compact_spec(&policy, window as f64, reserved).map_err(pressure_error)?;
        if (measurement.total_tokens as f64) < spec.threshold_tokens {
            return Ok(None);
        }
        if let Some(pruner) = &pruner {
            pruner.prune_session(agent)?;
            measurement = measure_events(&session.events()?, Some(header))?;
        }
        if (measurement.total_tokens as f64) < spec.threshold_tokens {
            return Ok(None);
        }
        let mut result = None;
        let mut attempt = 0.0;
        while attempt <= spec.compaction_retries {
            let view = SessionView::of(&*session)?;
            let Some((start, end)) = select_compactable_range(&view, &measurement, spec.retain_tokens)? else {
                if result.is_none() && !require_below {
                    return Ok(None);
                }
                return Err(CompactionError::plain(format!(
                    "no safe compaction range can reduce context below threshold ({} estimated tokens >= threshold {})",
                    measurement.total_tokens,
                    num(spec.threshold_tokens)
                )));
            };
            result = Some(self.compact_region(agent, start, end, Some(signal)).await?);
            measurement = measure_events(&session.events()?, Some(header))?;
            if (measurement.total_tokens as f64) < spec.threshold_tokens {
                return Ok(result);
            }
            attempt += 1.0;
        }
        Err(CompactionError::plain(format!(
            "compaction still above threshold after {} compaction attempts ({} estimated tokens >= threshold {})",
            num(spec.compaction_retries + 1.0),
            measurement.total_tokens,
            num(spec.threshold_tokens)
        )))
    }

    /// `compactIfNeeded(agent, 'context-overflow', signal)`: land the
    /// model-free pass, then summarize everything that can be summarized
    /// (retain nothing), bypassing the pressure threshold.
    pub async fn compact_overflow(&self, agent: &AgentRef, signal: &Signal) -> Result<Option<CompactionResult>, CompactionError> {
        let session = session_of(agent)?;
        let Some(header) = request_header(&session.events()?) else {
            return Ok(None);
        };
        if route_of(&header["config"]).is_none() {
            return Ok(None);
        }
        if let Some(pruner) = self.ctx.get::<ToolResultPruner>("toolResultPruner") {
            pruner.prune_session(agent)?;
        }
        let measurement = measure_events(&session.events()?, None)?;
        let view = SessionView::of(&*session)?;
        let Some((start, end)) = select_compactable_range(&view, &measurement, 0.0)? else {
            return Ok(None);
        };
        self.compact_region(agent, start, end, Some(signal)).await.map(Some)
    }

    fn replace_generation(agent: &AgentRef) -> Result<u64, String> {
        Ok(SessionSurface::of_events(&session_of(agent)?.events()?)?.replace_generation)
    }

    /// The `agent/request-error` overflow recovery (index.ts:240): compact
    /// the routed session and retry, at most `maxOverflowRetries` times per
    /// sequence, and only when the surface was actually replaced.
    async fn on_request_error(
        self: Arc<Self>,
        input: Arc<RequestError>,
        next: Next<Option<RequestErrorAction>>,
    ) -> Result<Option<RequestErrorAction>, String> {
        let aborted = |signal: &Signal| *signal.borrow();
        if input.failure["code"] != CONTEXT_WINDOW_EXCEEDED_CODE || aborted(&input.signal) {
            return next().await;
        }
        let agent = &input.agent;
        let Some(header) = request_header(&session_of(agent)?.events()?) else {
            return next().await;
        };
        let Some((provider, model)) = route_of(&header["config"]) else {
            return next().await;
        };
        let policy = resolve_target_policy(&self.config, &provider, &model);
        let key = (agent.id(), instance_of(agent));
        let retries = self.overflow_retries.lock().unwrap().get(&key).copied().unwrap_or(0.0);
        if retries >= policy.max_overflow_retries {
            return next().await;
        }
        let generation = Self::replace_generation(agent)?;
        match self.compact_overflow(agent, &input.signal).await {
            Err(error) => {
                if !aborted(&input.signal) && Self::replace_generation(agent)? > generation {
                    self.ctx.warn(format!(
                        "context-overflow compaction failed after durable surface progress: {}; retrying from the replacement surface",
                        error.message
                    ));
                    self.overflow_retries.lock().unwrap().insert(key, retries + 1.0);
                    return Ok(Some(RequestErrorAction::Retry));
                }
                self.ctx.warn(format!(
                    "context-overflow compaction failed: {}; {}",
                    error.message,
                    if aborted(&input.signal) {
                        "cancellation prevents retry"
                    } else {
                        "preserving the original request error"
                    }
                ));
                next().await
            }
            Ok(_) => {
                if aborted(&input.signal) || Self::replace_generation(agent)? <= generation {
                    return next().await;
                }
                self.overflow_retries.lock().unwrap().insert(key, retries + 1.0);
                Ok(Some(RequestErrorAction::Retry))
            }
        }
    }

    /// `compactIfNeeded(agent, 'pressure', signal)`.
    pub async fn compact_if_needed(&self, agent: &AgentRef, signal: &Signal) -> Result<Option<CompactionResult>, CompactionError> {
        let events = session_of(agent)?.events()?;
        let Some(header) = request_header(&events) else {
            return Ok(None);
        };
        if route_of(&header["config"]).is_none() {
            return Ok(None);
        }
        self.compact_pressure(agent, &header, signal, false).await
    }

    async fn on_pre_step(self: Arc<Self>, input: Arc<PreStep>, next: PreStepNext) -> Result<PreStepDecision, String> {
        self.options.observe(&input.agent, &input.provider, &input.model);
        if !self.config.auto {
            return next().await;
        }
        if *input.signal.borrow() {
            return next().await;
        }
        let events = session_of(&input.agent)?.events()?;
        let previous = request_header(&events);
        if let Some(switched) = switched_header(previous.as_ref(), &input.provider, &input.model, None) {
            if let Err(error) = self.compact_pressure(&input.agent, &switched, &input.signal, true).await {
                if *input.signal.borrow() {
                    return Err(error.message);
                }
                return Err(format!(
                    "Cannot switch to {}/{}: context compaction failed: {}. The previous request model is preserved; retry or select a model with a larger context window.",
                    input.provider, input.model, error.message
                ));
            }
            return next().await;
        }
        if let Err(error) = self.compact_if_needed(&input.agent, &input.signal).await {
            if let Some(key) = error.code.as_deref().and_then(|code| code.strip_prefix("TARGET_PRESSURE_CONFIG:")) {
                if !self.warned.lock().unwrap().insert(key.to_owned()) {
                    return next().await;
                }
            }
            self.ctx.warn(format!("step compaction failed: {}; continuing the turn", error.message));
        }
        next().await
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

struct CompactionBasicPlugin;

impl Plugin for CompactionBasicPlugin {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-compaction-basic"
    }
    fn inject(&self) -> Inject {
        // The original also injects `sessions` and `sessionProjections`.
        Inject::required(&["llm", "tokenMeter"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let engine = Arc::new(Engine {
            ctx: ctx.clone(),
            config: resolve_config(&config)?,
            warned: Mutex::default(),
            options: AgentOptions::default(),
            overflow_retries: Mutex::default(),
        });
        AgentStatusTracker::track(ctx)?;
        // Registered even without `auto`: it also feeds the interim
        // `AgentOptions` seam, and passes straight through then.
        let listener = engine.clone();
        ctx.on::<AgentPreStep>(Arc::new(move |input: Arc<PreStep>, next: PreStepNext| {
            Box::pin(listener.clone().on_pre_step(input, next))
                as BoxFuture<'static, Result<PreStepDecision, String>>
        }))?;
        // Overflow recovery (index.ts:229-289): an idle agent or a
        // successful response starts a fresh recovery sequence.
        let idle = Arc::downgrade(&engine);
        ctx.on::<AgentStatus>(Arc::new(move |agent: &AgentRef, status: &str| {
            if let Some(engine) = idle.upgrade().filter(|_| status == "idle") {
                engine.overflow_retries.lock().unwrap().remove(&(agent.id(), instance_of(agent)));
            }
        }))?;
        let answered = Arc::downgrade(&engine);
        super::interim_host::on_session_event(ctx, move |agent: &AgentRef, event: &Value| {
            if let Some(engine) = answered.upgrade().filter(|_| event["type"] == "assistant/message") {
                engine.overflow_retries.lock().unwrap().remove(&(agent.id(), instance_of(agent)));
            }
        })?;
        let overflow = engine.clone();
        ctx.on::<AgentRequestError>(Arc::new(
            move |input: Arc<RequestError>, next: Next<Option<RequestErrorAction>>| {
                Box::pin(overflow.clone().on_request_error(input, next))
                    as BoxFuture<'static, Result<Option<RequestErrorAction>, String>>
            },
        ))?;
        let disposed = Arc::downgrade(&engine);
        ctx.on::<AgentDisposed>(Arc::new(move |agent: &AgentRef| {
            if let Some(engine) = disposed.upgrade() {
                engine.options.forget(agent);
            }
        }))?;
        ctx.provide("compaction", engine, Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-compaction-basic")
        .then(|| Arc::new(CompactionBasicPlugin) as Arc<dyn Plugin>)
}
