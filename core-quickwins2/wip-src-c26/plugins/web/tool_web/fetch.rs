//! `fetch.ts`: the `web_fetch` tool, its rendering (turndown) and
//! presentation.
use super::{utf16_len, utf16_prefix, ToolError, EXTERNAL_WEB_CONTENT_NOTICE};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::BoxFuture;
use crate::plugins::web::runtime::{WebFetchBody, WebFetchRequest, WebFetchResult, WebRuntime};
use serde_json::{json, Value};
use std::sync::Arc;

const MAX_CONVERSION_DEPTH: usize = 512;
const VOID: &[&str] = &[
    "area", "base", "br", "col", "embed", "hr", "img", "input", "link", "meta", "param", "source",
    "track", "wbr",
];
const RAW_TEXT: &[&str] = &["script", "style", "noscript"];
const OMITTED: &str = "[HTML content omitted: unable to convert safely.]";
const TRUNCATION_FOOTER: &str =
    "\n\n(Content truncated. Fetch a more specific URL or section for the full text.)";

/// `parseFetchArgs`.
pub fn parse_fetch_args(args: &Value) -> Result<String, ToolError> {
    let url = args["url"].as_str().unwrap_or_default();
    if super::js_trim_space(url).is_empty() {
        return Err(ToolError::args("url must be a non-empty string"));
    }
    Ok(url.to_owned())
}

fn js_space(c: char) -> bool {
    super::js_space(c)
}

fn is_tag_boundary(c: Option<char>) -> bool {
    c.is_none_or(|c| c == '>' || c == '/' || js_space(c))
}

/// `findRawTextEnd`.
fn find_raw_text_end(lower: &[char], name: &str, from: usize) -> Option<usize> {
    let prefix: Vec<char> = format!("</{name}").chars().collect();
    let mut at = find(lower, &prefix, from)?;
    while !is_tag_boundary(lower.get(at + prefix.len()).copied()) {
        at = find(lower, &prefix, at + prefix.len())?;
    }
    Some(at)
}

fn find(haystack: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.is_empty() || from > haystack.len() {
        return None;
    }
    (from..=haystack.len().saturating_sub(needle.len())).find(|&at| haystack[at..].starts_with(needle))
}

/// `exceedsConversionDepth`: a bounded scan for more than 512 open
/// elements, before any parser runs.
pub fn exceeds_conversion_depth(html: &str) -> bool {
    let chars: Vec<char> = html.chars().collect();
    let lower: Vec<char> = chars
        .iter()
        .map(|c| {
            let mut lowered = c.to_lowercase();
            match (lowered.next(), lowered.next()) {
                (Some(single), None) => single,
                _ => *c,
            }
        })
        .collect();
    let mut open: Vec<String> = Vec::new();
    let mut offset = 0usize;
    let mut in_comment = false;
    let comment_end: Vec<char> = "-->".chars().collect();
    let comment_start: Vec<char> = "<!--".chars().collect();
    while offset < chars.len() {
        let start = chars[offset..].iter().position(|&c| c == '<').map(|at| at + offset);
        if in_comment {
            let end = find(&chars, &comment_end, offset);
            if let Some(end) = end {
                if start.is_none_or(|start| end < start) {
                    in_comment = false;
                    offset = end + 3;
                    continue;
                }
            }
        }
        let Some(start) = start else { break };
        if !in_comment && chars[start..].starts_with(&comment_start) {
            in_comment = true;
            offset = start + 4;
            continue;
        }
        let mut cursor = start + 1;
        let closing = chars.get(cursor) == Some(&'/');
        if closing {
            cursor += 1;
        }
        let name_start = cursor;
        while chars.get(cursor).is_some_and(|c| c.is_ascii_alphanumeric() || *c == '-') {
            cursor += 1;
        }
        if cursor == name_start || !chars[name_start].is_ascii_alphabetic() {
            offset = start + 1;
            continue;
        }
        let name: String = lower[name_start..cursor].iter().collect();
        let mut quote: Option<char> = None;
        while cursor < chars.len() {
            let c = chars[cursor];
            cursor += 1;
            match quote {
                Some(open_quote) => {
                    if c == open_quote {
                        quote = None;
                    }
                }
                None if c == '"' || c == '\'' => quote = Some(c),
                None if c == '>' => break,
                None => {}
            }
        }
        if chars.get(cursor - 1) != Some(&'>') {
            break;
        }
        if closing {
            if !in_comment && open.last() == Some(&name) {
                open.pop();
            }
        } else {
            // `html.charAt(last)` is '' (not whitespace) below index 0.
            let mut last = cursor as isize - 2;
            while last >= 0 && js_space(chars[last as usize]) {
                last -= 1;
            }
            let self_closing = last >= 0 && chars[last as usize] == '/';
            if !VOID.contains(&name.as_str()) && !self_closing {
                open.push(name.clone());
                if open.len() > MAX_CONVERSION_DEPTH {
                    return true;
                }
                if !in_comment && RAW_TEXT.contains(&name.as_str()) {
                    match find_raw_text_end(&lower, &name, cursor) {
                        Some(end) => {
                            offset = end;
                            continue;
                        }
                        None => break,
                    }
                }
            }
        }
        offset = cursor;
    }
    false
}

struct RenderedBody {
    text: String,
    source_truncated: bool,
}

/// `renderBody`: the body cut to `max_input_chars`, then converted.
fn render_body(body: &WebFetchBody, max_input_chars: usize) -> RenderedBody {
    let content = utf16_prefix(body.content(), max_input_chars);
    let source_truncated = content.len() != body.content().len();
    let text = match body {
        WebFetchBody::Html { .. } => {
            if exceeds_conversion_depth(content) {
                OMITTED.to_owned()
            } else {
                super::turndown::turndown(content).unwrap_or_else(|()| OMITTED.to_owned())
            }
        }
        WebFetchBody::Text { .. } => content.to_owned(),
    };
    RenderedBody { text, source_truncated }
}

/// `RenderedFetch`: the model text and whether anything was cut.
#[derive(Clone, Debug, PartialEq)]
pub struct RenderedFetch {
    pub text: String,
    pub truncated: bool,
}

/// `computeFetchOutput` (the original memoizes it per result and cap; the
/// handler renders once and reuses it for the meta).
pub fn render_fetch_output(result: &WebFetchResult, max_output_chars: usize) -> RenderedFetch {
    let header = format!(
        "Fetched {} (HTTP {})\n\n{EXTERNAL_WEB_CONTENT_NOTICE}\n\n",
        result.url, result.status_code
    );
    let rendered = render_body(&result.body, max_output_chars);
    let prefix = format!("{header}{}", rendered.text);
    let truncated = result.truncated || rendered.source_truncated || utf16_len(&prefix) > max_output_chars;
    let full = format!("{prefix}{}", if truncated { TRUNCATION_FOOTER } else { "" });
    if utf16_len(&full) <= max_output_chars {
        return RenderedFetch { text: full, truncated };
    }
    let footer = utf16_len(TRUNCATION_FOOTER);
    if max_output_chars < footer {
        return RenderedFetch {
            text: utf16_prefix(&full, max_output_chars).to_owned(),
            truncated,
        };
    }
    RenderedFetch {
        text: format!("{}{TRUNCATION_FOOTER}", utf16_prefix(&prefix, max_output_chars - footer)),
        truncated,
    }
}

/// `formatFetchOutput`.
pub fn format_fetch_output(result: &WebFetchResult, max_output_chars: usize) -> String {
    render_fetch_output(result, max_output_chars).text
}

/// `presentFetchCall`.
pub fn present_fetch_call(args: &Value) -> Value {
    let url = args["url"].as_str().unwrap_or_default();
    json!({"card": "generic", "title": url, "kind": "fetch", "rawInput": url})
}

/// `fetchMetaFromValue` from an already rendered output.
pub fn fetch_meta(value: &WebFetchResult, rendered: &RenderedFetch) -> Value {
    json!({"url": value.url, "statusCode": value.status_code, "truncated": rendered.truncated})
}

/// `fetchMetaFromValue`.
pub fn fetch_meta_from_value(value: &WebFetchResult, max_output_chars: usize) -> Value {
    fetch_meta(value, &render_fetch_output(value, max_output_chars))
}

/// `fetchMetaFromResult`.
pub fn fetch_meta_from_result(meta: Option<&Value>) -> Option<Value> {
    let object = meta?.as_object()?;
    let url = object.get("url")?.as_str()?;
    let status = object.get("statusCode").filter(|value| value.is_number())?;
    let truncated = object.get("truncated")?.as_bool()?;
    Some(json!({"url": url, "statusCode": status, "truncated": truncated}))
}

/// `presentFetchResult`.
pub fn present_fetch_result(args: &Value, outcome: &ToolOutcome) -> Option<Value> {
    if outcome.is_error {
        return None;
    }
    let meta = fetch_meta_from_result(outcome.meta.as_ref())?;
    Some(json!({
        "card": "web",
        "kind": "fetch",
        "title": args["url"].as_str().unwrap_or_default(),
        "url": meta["url"],
        "statusCode": meta["statusCode"],
        "truncated": meta["truncated"],
    }))
}

/// The `web_fetch` definition (the captured declaration).
pub fn definition() -> ToolDefinition {
    crate::plugins::captured::tool("web_fetch").expect("captured web_fetch")
}

/// The configured fetch tool.
pub struct FetchTool {
    pub web: Arc<WebRuntime>,
    pub parameters: Value,
    pub max_output_chars: usize,
}

impl FetchTool {
    /// `execute`, then `render` and `presentationMeta` over one rendering.
    pub async fn run(&self, call: &ToolInvocation) -> Result<ToolOutcome, ToolError> {
        let args = super::checked_arguments(&self.parameters, &call.arguments)?;
        let url = parse_fetch_args(&args)?;
        let result = self
            .web
            .fetch(WebFetchRequest { url }, Some(call.signal.clone()))
            .await
            .map_err(ToolError::Web)?;
        let rendered = render_fetch_output(&result, self.max_output_chars);
        let mut outcome = ToolOutcome::success(
            vec![json!({"type": "text", "text": rendered.text})],
            serde_json::to_value(&result).unwrap_or(Value::Null),
        );
        outcome.meta = Some(fetch_meta(&result, &rendered));
        Ok(outcome)
    }
}

pub struct FetchHandler(pub Arc<FetchTool>);

impl ToolHandler for FetchHandler {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("web_fetch")
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.0.clone();
        Box::pin(async move {
            match tool.run(&call).await {
                Ok(outcome) => outcome,
                Err(error) => error.outcome(),
            }
        })
    }
}
