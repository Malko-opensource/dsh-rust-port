//! `search.ts`: the `web_search` tool, its rendering and presentation.
use super::{js_space, js_trim_space, utf16_len, utf16_prefix, ToolError, EXTERNAL_WEB_CONTENT_NOTICE};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::registries::Signal;
use crate::plugin_host::BoxFuture;
use crate::plugins::web::interim_host;
use crate::plugins::web::runtime::{WebError, WebRuntime, WebSearchRequest, WebSearchResult, WebSearchSource};
use serde_json::{json, Map, Value};
use std::collections::HashSet;
use std::sync::Arc;

pub const WEB_SEARCH_MAX_RESULTS: u64 = 10;
pub const WEB_SEARCH_MAX_QUERIES: u64 = 10;
pub const WEB_SEARCH_SUMMARY_MAX_CHARS: u64 = 800;
const SUMMARY_ELLIPSIS: &str = "…";

/// `parseSearchArgs`: validated, de-duplicated queries in first-seen order.
pub fn parse_search_args(args: &Value, max_queries: u64) -> Result<Vec<String>, ToolError> {
    let queries: Vec<String> = args["queries"]
        .as_array()
        .map(|queries| {
            queries
                .iter()
                .map(|query| query.as_str().unwrap_or_default().to_owned())
                .collect()
        })
        .unwrap_or_default();
    if queries.is_empty() {
        return Err(ToolError::args("queries must contain at least one query"));
    }
    if queries.len() as u64 > max_queries {
        let noun = if max_queries == 1 { "query" } else { "queries" };
        return Err(ToolError::args(format!(
            "queries must contain at most {max_queries} {noun}"
        )));
    }
    if queries.iter().any(|query| js_trim_space(query).is_empty()) {
        return Err(ToolError::args("each query must be a non-empty string"));
    }
    let mut seen = HashSet::new();
    Ok(queries
        .into_iter()
        .filter(|query| seen.insert(query.clone()))
        .collect())
}

/// `new URL(url).hostname`, or the URL itself when it does not parse.
fn source_label(url: &str, title: Option<&str>) -> String {
    if let Some(title) = title.filter(|title| !title.is_empty()) {
        return title.to_owned();
    }
    match url::Url::parse(url) {
        Ok(parsed) => parsed.host_str().unwrap_or_default().to_owned(),
        Err(_) => url.to_owned(),
    }
}

/// `formatSearchOutput`.
pub fn format_search_output(result: &WebSearchResult) -> String {
    let mut parts: Vec<String> = vec![EXTERNAL_WEB_CONTENT_NOTICE.to_owned()];
    let content = result.content.as_deref().filter(|content| !content.is_empty());
    if let Some(content) = content {
        parts.push(content.to_owned());
    }
    if !result.sources.is_empty() {
        let lines: Vec<String> = result
            .sources
            .iter()
            .map(|source| {
                let label = source_label(&source.url, source.title.as_deref());
                let mut meta: Vec<String> = Vec::new();
                let excerpt = source
                    .summary
                    .as_deref()
                    .filter(|summary| !summary.is_empty())
                    .or(source.snippet.as_deref());
                if let Some(excerpt) = excerpt.filter(|excerpt| !excerpt.is_empty()) {
                    meta.push(excerpt.to_owned());
                }
                if let Some(published) = source.published_at.as_deref().filter(|at| !at.is_empty()) {
                    meta.push(format!("({published})"));
                }
                let suffix = if meta.is_empty() {
                    String::new()
                } else {
                    format!(" — {}", meta.join(" "))
                };
                format!("- [{label}]({}){suffix}", source.url)
            })
            .collect();
        parts.push(format!("Sources:\n{}", lines.join("\n")));
    } else if content.is_none() {
        parts.push("No results found.".into());
    }
    if result.truncated {
        parts.push(format!(
            "(Showing the first {} sources. Refine the query for more.)",
            result.sources.len()
        ));
    }
    parts.push("Cite the relevant URLs above as markdown links in your answer.".into());
    parts.join("\n\n")
}

/// `presentSearchCall`.
pub fn present_search_call(args: &Value) -> Value {
    let title = query_title(args);
    json!({"card": "generic", "title": title, "kind": "search", "rawInput": title})
}

fn query_title(args: &Value) -> String {
    args["queries"]
        .as_array()
        .map(|queries| {
            queries
                .iter()
                .map(|query| query.as_str().map(str::to_owned).unwrap_or_else(|| query.to_string()))
                .collect::<Vec<_>>()
                .join(", ")
        })
        .unwrap_or_default()
}

/// `projectSource`: the display fields of a source (no summary).
fn project_source(source: &WebSearchSource) -> Value {
    let mut out = Map::new();
    out.insert("url".into(), source.url.clone().into());
    if let Some(title) = &source.title {
        out.insert("title".into(), title.clone().into());
    }
    if let Some(snippet) = &source.snippet {
        out.insert("snippet".into(), snippet.clone().into());
    }
    if let Some(published) = &source.published_at {
        out.insert("publishedAt".into(), published.clone().into());
    }
    Value::Object(out)
}

/// `modelSource`: the display fields plus a whitespace-collapsed summary
/// bounded to `summary_max_chars` UTF-16 units, the ellipsis included.
fn model_source(source: &WebSearchSource, summary_max_chars: u64) -> WebSearchSource {
    let collapsed = collapse_whitespace(source.summary.as_deref().unwrap_or(""));
    let summary = js_trim_space(&collapsed).to_owned();
    let mut out = WebSearchSource {
        url: source.url.clone(),
        title: source.title.clone(),
        snippet: source.snippet.clone(),
        summary: None,
        published_at: source.published_at.clone(),
    };
    if summary.is_empty() {
        return out;
    }
    let bounded = if utf16_len(&summary) as u64 <= summary_max_chars {
        summary
    } else {
        let keep = summary_max_chars.saturating_sub(utf16_len(SUMMARY_ELLIPSIS) as u64) as usize;
        format!("{}{SUMMARY_ELLIPSIS}", utf16_prefix(&summary, keep))
    };
    out.summary = Some(bounded);
    out
}

/// `.replace(/\s+/gu, ' ')`.
fn collapse_whitespace(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_space = false;
    for c in text.chars() {
        if js_space(c) {
            if !in_space {
                out.push(' ');
            }
            in_space = true;
        } else {
            out.push(c);
            in_space = false;
        }
    }
    out
}

/// `searchMetaFromValue`.
pub fn search_meta_from_value(value: &WebSearchResult) -> Value {
    let mut meta = json!({
        "sources": value.sources.iter().map(project_source).collect::<Vec<_>>(),
        "truncated": value.truncated,
    });
    if let Some(content) = &value.content {
        meta["answer"] = content.clone().into();
    }
    meta
}

fn is_web_source(value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return false;
    };
    let optional = |key: &str| object.get(key).is_none_or(Value::is_string);
    object.get("url").is_some_and(Value::is_string)
        && optional("title")
        && optional("snippet")
        && optional("publishedAt")
}

/// `searchMetaFromResult`: the typed meta, or `None` for malformed meta.
pub fn search_meta_from_result(meta: Option<&Value>) -> Option<Value> {
    let object = meta?.as_object()?;
    let sources = object.get("sources")?.as_array()?;
    if !sources.iter().all(is_web_source) {
        return None;
    }
    let truncated = object.get("truncated")?.as_bool()?;
    let mut out = json!({"sources": sources, "truncated": truncated});
    match object.get("answer") {
        None => {}
        Some(Value::String(answer)) => out["answer"] = answer.clone().into(),
        Some(_) => return None,
    }
    Some(out)
}

/// `presentSearchResult`.
pub fn present_search_result(args: &Value, outcome: &ToolOutcome) -> Option<Value> {
    if outcome.is_error {
        return None;
    }
    let meta = search_meta_from_result(outcome.meta.as_ref())?;
    let mut view = json!({
        "card": "web",
        "kind": "search",
        "title": query_title(args),
        "sources": meta["sources"],
        "truncated": meta["truncated"],
    });
    if let Some(answer) = meta.get("answer") {
        view["answer"] = answer.clone();
    }
    Some(view)
}

/// `runSearchQueries`: one search, or concurrent searches whose first
/// failure aborts the others and is reported after all settle.
async fn run_search_queries(
    web: Arc<WebRuntime>,
    queries: Vec<String>,
    max_results: u64,
    llm_provider: Option<String>,
    signal: Signal,
) -> Result<WebSearchResult, WebError> {
    let request = |query: &str| WebSearchRequest {
        query: query.to_owned(),
        max_results: Some(max_results as usize),
        llm_provider: llm_provider.clone(),
    };
    if queries.len() == 1 {
        return web.search(request(&queries[0]), Some(signal)).await;
    }
    // `AbortSignal.any([signal, controller.signal])`.
    let (batch, batch_signal) = tokio::sync::watch::channel(*signal.borrow());
    let batch = Arc::new(batch);
    let forward = {
        let batch = batch.clone();
        let mut caller = signal.clone();
        tokio::spawn(async move {
            if caller.wait_for(|aborted| *aborted).await.is_ok() {
                batch.send_replace(true);
            }
        })
    };
    let mut searches = tokio::task::JoinSet::new();
    for (index, query) in queries.iter().enumerate() {
        let web = web.clone();
        let request = request(query);
        let signal = batch_signal.clone();
        searches.spawn(async move { (index, web.search(request, Some(signal)).await) });
    }
    let mut results: Vec<Option<WebSearchResult>> = vec![None; queries.len()];
    let mut first_failure: Option<WebError> = None;
    while let Some(joined) = searches.join_next().await {
        let (index, result) = joined.map_err(|error| WebError::plain(error.to_string()))?;
        match result {
            Ok(result) => results[index] = Some(result),
            Err(error) => {
                if first_failure.is_none() {
                    first_failure = Some(error);
                }
                batch.send_replace(true);
            }
        }
    }
    forward.abort();
    if let Some(error) = first_failure {
        return Err(error);
    }
    let results: Vec<WebSearchResult> = results.into_iter().map(Option::unwrap).collect();
    Ok(merge_search_results(&queries, &results, max_results as usize))
}

/// `mergeSearchResults`: round-robin by rank, de-duplicated by URL, capped.
fn merge_search_results(queries: &[String], results: &[WebSearchResult], max_results: usize) -> WebSearchResult {
    let mut seen = HashSet::new();
    let mut sources = Vec::new();
    let ranks = results.iter().map(|result| result.sources.len()).max().unwrap_or(0);
    let mut dropped = false;
    'merge: for rank in 0..ranks {
        for result in results {
            if let Some(source) = result.sources.get(rank) {
                if seen.insert(source.url.clone()) {
                    if sources.len() == max_results {
                        dropped = true;
                        break 'merge;
                    }
                    sources.push(source.clone());
                }
            }
        }
    }
    let contents: Vec<String> = results
        .iter()
        .zip(queries)
        .filter_map(|(result, query)| {
            result
                .content
                .as_deref()
                .filter(|content| !content.is_empty())
                .map(|content| format!("### {query}\n\n{content}"))
        })
        .collect();
    WebSearchResult {
        content: (!contents.is_empty()).then(|| contents.join("\n\n")),
        sources,
        truncated: results.iter().any(|result| result.truncated) || dropped,
    }
}

/// The `web_search` definition: the captured declaration, with the
/// configured query cap in the `queries` description.
pub fn definition(max_queries: u64) -> ToolDefinition {
    let mut definition = crate::plugins::captured::tool("web_search").expect("captured web_search");
    definition.parameters["properties"]["queries"]["description"] =
        format!("1–{max_queries} search queries; their results are merged.").into();
    definition
}

/// The configured search tool.
pub struct SearchTool {
    pub web: Arc<WebRuntime>,
    pub parameters: Value,
    pub max_results: u64,
    pub max_queries: u64,
    pub summary_max_chars: u64,
}

impl SearchTool {
    /// The tool's `execute` followed by the definition's `render` and
    /// `presentationMeta` (what `defineTool` wires around it).
    pub async fn run(&self, call: &ToolInvocation) -> Result<ToolOutcome, ToolError> {
        let args = super::checked_arguments(&self.parameters, &call.arguments)?;
        let queries = parse_search_args(&args, self.max_queries)?;
        let llm_provider = interim_host::request_provider(&call.agent);
        let result = run_search_queries(
            self.web.clone(),
            queries,
            self.max_results,
            llm_provider,
            call.signal.clone(),
        )
        .await
        .map_err(ToolError::Web)?;
        let value = WebSearchResult {
            content: result.content,
            sources: result
                .sources
                .iter()
                .map(|source| model_source(source, self.summary_max_chars))
                .collect(),
            truncated: result.truncated,
        };
        let mut outcome = ToolOutcome::success(
            vec![json!({"type": "text", "text": format_search_output(&value)})],
            serde_json::to_value(&value).unwrap_or(Value::Null),
        );
        outcome.meta = Some(search_meta_from_value(&value));
        Ok(outcome)
    }
}

pub struct SearchHandler(pub Arc<SearchTool>);

impl ToolHandler for SearchHandler {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema("web_search")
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
