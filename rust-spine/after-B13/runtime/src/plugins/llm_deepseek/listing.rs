//! packages/llm/llm-deepseek/src/listing.ts: the DeepSeek `GET /models` listing, one
//! authenticated request and per-entry decoding.
use super::LlmError;
use icu_properties::props::{BidiControl, DefaultIgnorableCodePoint, GeneralCategory, WhiteSpace};
use icu_properties::{CodePointMapData, CodePointSetData};
use serde_json::{json, Map, Value};
use std::time::Duration;

/// `APP_IDENTITY.product`.
pub const PRODUCT: &str = "deepseek-harness";
/// `APP_IDENTITY.version`.
pub const VERSION: &str = "0.2.3-alpha.3";
/// The `User-Agent` every provider request sends (`attributionHeaders()`).
pub const USER_AGENT: &str = "deepseek-harness/0.2.3-alpha.3 (+https://github.com/deepseek-ai/deepseek-harness)";
/// `MAX_BADGE_TEXT_LENGTH`.
pub const MAX_BADGE_TEXT_LENGTH: usize = 12;
const BADGE_TONES: [&str; 4] = ["neutral", "info", "success", "warning"];

/// `ClientRequirement`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Requirement {
    None,
    MinVersion(String),
    Invalid,
}

/// `ListedFacts`.
#[derive(Clone, Debug, PartialEq)]
pub struct ListedFacts {
    pub input_modalities: Vec<String>,
    pub context_window: Option<f64>,
    pub max_output_tokens: Option<f64>,
    /// `in-history` or `leading-only`.
    pub system_prompt_update: Option<String>,
    /// `in-history`, `addition-only` or `leading-only`.
    pub tool_update: Option<String>,
}

/// `ListedCapabilities`.
#[derive(Clone, Debug, PartialEq)]
pub enum Capabilities {
    Usable(ListedFacts),
    Unusable(String),
}

/// `ListedBadge`.
#[derive(Clone, Debug, PartialEq)]
pub enum ListedBadge {
    /// `{text, tone}` (`LlmModelBadge`).
    Badge(Value),
    Invalid(String),
}

/// `ListingEntry`.
#[derive(Clone, Debug, PartialEq)]
pub struct ListingEntry {
    pub id: String,
    pub name: Option<String>,
    pub requirement: Requirement,
    pub capabilities: Capabilities,
    pub badge: Option<ListedBadge>,
}

/// `ModelListing`.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelListing {
    pub entries: Vec<ListingEntry>,
    pub skipped: usize,
}

fn fields_of(value: &Value) -> Option<&Map<String, Value>> {
    value.as_object()
}

/// Listed modalities this build sends, in listing order without repeats.
fn known_modalities(value: &Value) -> Option<Vec<String>> {
    let listed = value.as_array()?;
    let position = |modality: &str| listed.iter().position(|item| item.as_str() == Some(modality));
    let mut known: Vec<(usize, &str)> =
        ["text", "image"].into_iter().filter_map(|modality| position(modality).map(|at| (at, modality))).collect();
    known.sort_by_key(|(at, _)| *at);
    Some(known.into_iter().map(|(_, modality)| modality.to_owned()).collect())
}

enum Capacity {
    Absent,
    Valid(f64),
    Invalid,
}

fn capacity(value: Option<&Value>) -> Capacity {
    match value {
        None => Capacity::Absent,
        Some(value) => match value.as_f64() {
            Some(number) if value.is_number() && crate::scalar_ops::safe_integer(number) && number > 0.0 => Capacity::Valid(number),
            _ => Capacity::Invalid,
        },
    }
}

fn requirement_of(entry: &Map<String, Value>) -> Requirement {
    let Some(requirements) = entry.get("client_requirements") else {
        return Requirement::None;
    };
    let Some(requirements) = fields_of(requirements) else {
        return Requirement::Invalid;
    };
    let Some(declared) = requirements.get(PRODUCT) else {
        return Requirement::None;
    };
    let Some(own) = fields_of(declared) else {
        return Requirement::Invalid;
    };
    match own.get("min_version") {
        None => Requirement::None,
        Some(Value::String(version)) if !version.is_empty() => Requirement::MinVersion(version.clone()),
        Some(_) => Requirement::Invalid,
    }
}

/// `String.prototype.trim`.
fn js_trim(text: &str) -> &str {
    crate::plugins::mcp::wire::js_trim(text)
}

/// `badgeText(value)`: one trimmed, visible text on one line of at most 12 graphemes.
fn badge_text(value: &Value) -> Option<String> {
    let raw = value.as_str()?;
    let text = js_trim(raw);
    let length = crate::plugins::terminal_controller::graphemes::graphemes(text).len();
    let white = CodePointSetData::new::<WhiteSpace>();
    let ignorable = CodePointSetData::new::<DefaultIgnorableCodePoint>();
    let bidi = CodePointSetData::new::<BidiControl>();
    let category = CodePointMapData::<GeneralCategory>::new();
    let visible = text.chars().any(|c| !white.contains(c) && !ignorable.contains(c));
    let unreadable = raw.chars().any(|c| {
        matches!(
            category.get(c),
            GeneralCategory::Control | GeneralCategory::LineSeparator | GeneralCategory::ParagraphSeparator
        ) || bidi.contains(c)
    });
    (length <= MAX_BADGE_TEXT_LENGTH && visible && !unreadable).then(|| text.to_owned())
}

fn language_id(text: &str) -> bool {
    let mut parts = text.split('-');
    let first = parts.next().unwrap_or_default();
    (2..=8).contains(&first.len())
        && first.bytes().all(|b| b.is_ascii_lowercase())
        && parts.all(|part| (1..=8).contains(&part.len()) && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))
}

/// `localizedBadgeText(value)`.
fn localized_badge_text(value: &Value) -> Option<Value> {
    if value.is_string() {
        return badge_text(value).map(Value::String);
    }
    let variants = fields_of(value)?;
    let mut texts = Map::new();
    for (language, variant) in variants {
        let text = badge_text(variant);
        if !language_id(language) || text.is_none() {
            return None;
        }
        texts.insert(language.clone(), text?.into());
    }
    // `{...translations, en}` requires English and keeps the declared order.
    texts.get("en")?;
    Some(Value::Object(texts))
}

fn own_metadata() -> String {
    format!("client_metadata[\"{PRODUCT}\"]")
}

enum Optional<'a> {
    Absent,
    Object(&'a Map<String, Value>),
    NotObject,
}

fn optional_fields(value: Option<&Value>) -> Optional<'_> {
    match value {
        None | Some(Value::Null) => Optional::Absent,
        Some(value) => fields_of(value).map_or(Optional::NotObject, Optional::Object),
    }
}

fn badge_of(entry: &Map<String, Value>) -> Option<ListedBadge> {
    let metadata = match optional_fields(entry.get("client_metadata")) {
        Optional::NotObject => return Some(ListedBadge::Invalid("client_metadata is not an object".into())),
        Optional::Absent => return None,
        Optional::Object(metadata) => metadata,
    };
    let own = match optional_fields(metadata.get(PRODUCT)) {
        Optional::NotObject => return Some(ListedBadge::Invalid(format!("{} is not an object", own_metadata()))),
        Optional::Absent => return None,
        Optional::Object(own) => own,
    };
    let declared = match optional_fields(own.get("badge")) {
        Optional::NotObject => return Some(ListedBadge::Invalid(format!("{}.badge is not an object", own_metadata()))),
        Optional::Absent => return None,
        Optional::Object(declared) => declared,
    };
    let Some(text) = declared.get("text").and_then(localized_badge_text) else {
        return Some(ListedBadge::Invalid(format!(
            "{}.badge.text is not a string or an object of lowercase language ids including \"en\", each text 1 to {MAX_BADGE_TEXT_LENGTH} characters on one line",
            own_metadata()
        )));
    };
    let tone = declared
        .get("tone")
        .and_then(Value::as_str)
        .filter(|tone| BADGE_TONES.contains(tone))
        .unwrap_or("neutral");
    Some(ListedBadge::Badge(json!({"text": text, "tone": tone})))
}

fn capabilities_of(entry: &Map<String, Value>) -> Capabilities {
    let messages = entry
        .get("api_capabilities")
        .and_then(fields_of)
        .and_then(|capabilities| capabilities.get("anthropic_messages"))
        .and_then(fields_of);
    let Some(messages) = messages else {
        return Capabilities::Unusable("declares no api_capabilities.anthropic_messages".into());
    };
    let outputs = match entry.get("output_modalities") {
        None => Some(vec!["text".to_owned()]),
        Some(value) => known_modalities(value),
    };
    if !outputs.is_some_and(|outputs| outputs.iter().any(|modality| modality == "text")) {
        return Capabilities::Unusable("declares no text output".into());
    }
    let inputs = match entry.get("input_modalities") {
        None => Some(vec!["text".to_owned()]),
        Some(value) => known_modalities(value),
    };
    let Some(inputs) = inputs.filter(|inputs| !inputs.is_empty()) else {
        return Capabilities::Unusable("declares no input modality DeepSeek Harness supports".into());
    };
    let (context_window, max_output_tokens) = match (capacity(entry.get("context_window")), capacity(entry.get("max_output_tokens"))) {
        (Capacity::Invalid, _) | (_, Capacity::Invalid) => {
            return Capabilities::Unusable("declares an invalid context_window or max_output_tokens".into())
        }
        (context, output) => (
            match context {
                Capacity::Valid(value) => Some(value),
                _ => None,
            },
            match output {
                Capacity::Valid(value) => Some(value),
                _ => None,
            },
        ),
    };
    let declared = |key: &str| messages.get(key).filter(|value| !value.is_null());
    let system_prompt_update = declared("system_prompt_update")
        .map(|value| if value.as_str() == Some("in-history") { "in-history" } else { "leading-only" }.to_owned());
    let tool_update = declared("tool_update").map(|value| match value.as_str() {
        Some(mode @ ("in-history" | "addition-only")) => mode.to_owned(),
        _ => "leading-only".to_owned(),
    });
    Capabilities::Usable(ListedFacts { input_modalities: inputs, context_window, max_output_tokens, system_prompt_update, tool_update })
}

/// `parseModelListing(body)`.
pub fn parse_model_listing(body: &Value) -> Result<ModelListing, LlmError> {
    let Some(data) = body.as_object().and_then(|body| body.get("data")).and_then(Value::as_array) else {
        return Err(LlmError::new("DeepSeek model listing has no \"data\" array", "INVALID_RESPONSE"));
    };
    let mut entries = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for row in data {
        let Some(entry) = fields_of(row) else { continue };
        let Some(id) = entry.get("id").and_then(Value::as_str).filter(|id| !id.is_empty()) else { continue };
        if !seen.insert(id.to_owned()) {
            continue;
        }
        entries.push(ListingEntry {
            id: id.to_owned(),
            name: entry.get("name").and_then(Value::as_str).filter(|name| !name.is_empty()).map(str::to_owned),
            requirement: requirement_of(entry),
            capabilities: capabilities_of(entry),
            badge: badge_of(entry),
        });
    }
    if entries.is_empty() {
        return Err(LlmError::new("DeepSeek model listing contains no model entry", "INVALID_RESPONSE"));
    }
    Ok(ModelListing { skipped: data.len() - entries.len(), entries })
}

/// `requestModelListing(url, headers, signal)`: one GET without redirects, bounded by
/// `timeout_ms` (the `MODEL_LISTING_TIMEOUT` deadline) and `signal`.
pub async fn request_model_listing(
    url: &str,
    headers: &[(String, String)],
    timeout_ms: f64,
    mut signal: crate::plugin_host::registries::Signal,
) -> Result<ModelListing, LlmError> {
    let client = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| LlmError::new(format!("could not reach {url}"), "TRANSPORT"))?;
    let mut request = client.get(url).header("user-agent", USER_AGENT).header("accept", "application/json");
    for (name, value) in headers {
        request = request.header(name.as_str(), value.as_str());
    }
    let exchange = async {
        let response = request.send().await?;
        let status = response.status();
        let text = response.text().await?;
        Ok::<_, reqwest::Error>((status, text))
    };
    let deadline = tokio::time::sleep(Duration::from_secs_f64(timeout_ms.max(1.0) / 1000.0));
    let outcome = tokio::select! {
        biased;
        _ = super::fired(&mut signal) => {
            return Err(LlmError::new(format!("DeepSeek model listing request to {url} was aborted"), "ABORTED"));
        }
        _ = deadline => {
            return Err(LlmError::new(
                format!("DeepSeek model listing request to {url} timed out after {} ms", crate::scalar_ops::number_text(timeout_ms)),
                "TIMEOUT",
            ));
        }
        outcome = exchange => outcome,
    };
    let (status, text) = outcome.map_err(|_| LlmError::new(format!("could not reach {url}"), "TRANSPORT"))?;
    // `redirect: 'error'`: a redirect status is a network error.
    if matches!(status.as_u16(), 301 | 302 | 303 | 307 | 308) {
        return Err(LlmError::new(format!("could not reach {url}"), "TRANSPORT"));
    }
    if !status.is_success() {
        let mut error = LlmError::new(format!("{url} answered HTTP {}", status.as_u16()), format!("HTTP_{}", status.as_u16()));
        error.status = Some(status.as_u16());
        return Err(error);
    }
    let body: Value = serde_json::from_str(&text).map_err(|_| LlmError::new(format!("{url} did not answer with JSON"), "INVALID_RESPONSE"))?;
    parse_model_listing(&body)
}

#[cfg(test)]
#[path = "listing_tests.rs"]
mod tests;
