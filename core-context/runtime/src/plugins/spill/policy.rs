//! `@deepseek-ai/dsh-spill-policy` (packages/spill/spill-policy/src/index.ts):
//! token-budgeted tool content with a recoverable spill of the full text.
//!
//! An accepted tool result whose estimated tokens exceed `maxInlineTokens`
//! is saved through `spillStore` and replaced by its retained head and tail,
//! a `[...]` gap and the spill notice. Every failure (no owner, no backend, a
//! rejected save, a notice larger than the cap, unpriceable images) keeps
//! the original content and is reported as a warning.
//!
//! Design note (original 841f76d → Rust):
//! - The listener is a `tools/post-execute` waterfall registered with
//!   `prepend`. The port's tools registry has no such event yet (spine ask
//!   20), so the decision logic is the pure [`post_execute`] over the seam
//!   types of [`super::interim_host`], and [`listener`] builds the waterfall
//!   listener the registry will call. Until the event exists, `apply`
//!   validates the configuration and registers nothing.
//! - `tools/ptc-dispatch-log` is not ported: the port has no PTC runtime.
//! - Images: the port's `llm` service has no `imageRequestPricing`, so a
//!   result with images takes the original's "the current model has no image
//!   token calculator" branch and keeps its inline content.
use super::interim_host::{PostToolDecision, ToolExecution};
use super::{SaveTextSpill, SpillOwner, SpillSource, SpillStoreService};
use crate::leaf_modules::output_retention::Omitted;
use crate::leaf_modules::spill_notice::format_spill_notice;
use crate::plugin_host::registries::tools::ToolOutcome;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::agentflow::token_meter::estimate_content;
use serde_json::{json, Value};
use std::sync::Arc;

/// Cordis plugin identity (`name`).
pub const NAME: &str = "spill-policy";

const GAP: &str = "\n\n[...]\n\n";

/// Where the policy finds its services and reports failures.
#[derive(Clone)]
pub struct PolicyEnv {
    pub max_tokens: u64,
    /// The `spillStore` service at call time.
    pub spill_store: Arc<dyn Fn() -> Option<SpillStoreService> + Send + Sync>,
    /// `ctx.logger.warn`.
    pub warn: Arc<dyn Fn(&str) + Send + Sync>,
}

fn js_number(value: f64) -> String {
    crate::plugins::fs::schema::js_number(value)
}

/// `Config`: `maxInlineTokens` (a non-negative safe integer) or `None`,
/// which disables the plugin.
pub fn parse_config(config: &Value) -> Result<Option<u64>, String> {
    let cap = match config.get("maxInlineTokens") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Number(number)) => number.as_f64().unwrap_or(f64::NAN),
        Some(Value::String(text)) => {
            return Err(format!("$.maxInlineTokens expected number but got {text}"))
        }
        Some(other) => {
            return Err(format!("$.maxInlineTokens expected number but got {other}"))
        }
    };
    if cap.fract() != 0.0 || cap.abs() > 9_007_199_254_740_991.0 || cap < 0.0 {
        return Err(format!(
            "spill-policy: maxInlineTokens must be a non-negative integer (got {})",
            js_number(cap)
        ));
    }
    Ok(Some(cap as u64))
}

fn retainable(content: &[Value]) -> bool {
    content
        .iter()
        .all(|block| block["type"] == "text" || block["type"] == "image")
}

fn text(text: impl Into<String>) -> Value {
    json!({"type": "text", "text": text.into()})
}

fn text_bytes(content: &[Value]) -> u64 {
    content
        .iter()
        .filter(|block| block["type"] == "text")
        .map(|block| block["text"].as_str().unwrap_or_default().len() as u64)
        .sum()
}

/// The price of one retained block. Requested images need the model's
/// image token calculator, which the port's `llm` service does not offer.
fn pricing(images: usize) -> Result<impl Fn(&Value) -> u64, String> {
    if images > 0 {
        return Err("Error: the current model has no image token calculator".into());
    }
    Ok(|block: &Value| estimate_content(std::slice::from_ref(block)))
}

/// `fullText`: the ordered text. An image needs a readable attachment path
/// (attachments and fs services), which pricing already ruled out.
fn full_text(content: &[Value]) -> Result<String, String> {
    let mut out = String::new();
    for block in content {
        if block["type"] == "text" {
            out.push_str(block["text"].as_str().unwrap_or_default());
        } else {
            return Err(format!(
                "Error: image {} has no readable attachment path",
                block["attachment"]["attachmentId"].as_str().unwrap_or_default()
            ));
        }
    }
    Ok(out)
}

/// `bound`: the recoverably bounded copy of `content`, or `None` to keep it.
/// The error is the warning's `String(error)` text.
async fn bound_inner(
    env: &PolicyEnv,
    exec: &ToolExecution,
    content: &[Value],
    tool_name: &str,
    call_id: &str,
    label: &str,
) -> Result<Option<Vec<Value>>, String> {
    let max = env.max_tokens;
    let image_count = content.iter().filter(|block| block["type"] == "image").count();
    let price = pricing(image_count)?;
    if content.iter().map(&price).sum::<u64>() <= max {
        return Ok(None);
    }
    let owner = exec
        .agent
        .as_ref()
        .map(|agent| agent.id())
        .ok_or_else(|| format!("Error: no session owner for {tool_name} {label}"))?;
    let store = (env.spill_store)().ok_or("Error: no ctx.spillStore backend loaded")?;
    let spill = store
        .save_text(SaveTextSpill {
            owner: SpillOwner { session_id: owner },
            source: SpillSource::Tool {
                tool_name: tool_name.to_owned(),
                call_id: call_id.to_owned(),
                label: label.to_owned(),
            },
            suggested_name: format!("{tool_name}.txt"),
            content: full_text(content)?,
        })
        .await?;
    let locator: Vec<u16> = spill.locator.encode_utf16().collect();
    let hint: Vec<u16> = spill.retrieval_hint.encode_utf16().collect();
    let notice = |bytes: u64, count: u64| {
        String::from_utf16_lossy(&format_spill_notice(
            Omitted::Exact(bytes as f64),
            &locator,
            &hint,
            count as f64,
        ))
    };
    let worst = notice(text_bytes(content), image_count as u64);
    let reserved = price(&text(GAP)) + price(&text(format!("\n\n{worst}")));
    if price(&text(worst.clone())) > max {
        return Err(format!(
            "Error: spill notice for {tool_name} exceeds maxInlineTokens"
        ));
    }
    let retained = super::retention::retain_content(content, max.saturating_sub(reserved), &price);
    let footer = notice(retained.omitted_bytes, retained.omitted_images);
    let result: Vec<Value> = if retained.head.is_empty() && retained.tail.is_empty() {
        vec![text(footer)]
    } else {
        let mut result = retained.head;
        result.push(text(GAP));
        result.extend(retained.tail);
        result.push(text(format!("\n\n{footer}")));
        result
    };
    // Adjacent text has one framing cost on the wire and in the preview.
    let mut merged: Vec<Value> = Vec::new();
    for block in result {
        if block["type"] == "text" {
            if let Some(previous) = merged.last_mut().filter(|previous| previous["type"] == "text") {
                let joined = format!(
                    "{}{}",
                    previous["text"].as_str().unwrap_or_default(),
                    block["text"].as_str().unwrap_or_default()
                );
                previous["text"] = Value::String(joined);
                continue;
            }
        }
        merged.push(block);
    }
    Ok(Some(merged))
}

/// `bound` with failures reported and the content kept.
pub async fn bound(
    env: &PolicyEnv,
    exec: &ToolExecution,
    content: &[Value],
    tool_name: &str,
    call_id: &str,
    label: &str,
) -> Option<Vec<Value>> {
    if !retainable(content) {
        return None;
    }
    match bound_inner(env, exec, content, tool_name, call_id, label).await {
        Ok(retained) => retained,
        Err(error) => {
            (env.warn)(&format!("spill-policy: {error}; keeping the inline content"));
            None
        }
    }
}

/// `createUserMessage({ content, source: { kind: 'ptc-mode' } })`.
fn ptc_mode_message(content: Vec<Value>) -> Value {
    json!({
        "content": content,
        "source": {"kind": "ptc-mode"},
        "role": "user",
        "id": crate::plugins::new_id(),
    })
}

/// The `tools/post-execute` transformation applied to the downstream
/// `decision` (what `next()` returned).
pub async fn post_execute(
    env: &PolicyEnv,
    exec: &ToolExecution,
    result: &ToolOutcome,
    decision: PostToolDecision,
) -> PostToolDecision {
    let PostToolDecision::Accept {
        content,
        value: None,
        additional_contexts,
    } = &decision
    else {
        return decision;
    };
    if exec.name == "read" {
        return decision;
    }
    let content = content.clone().unwrap_or_else(|| result.content.clone());
    let has_images = content.iter().any(|block| block["type"] == "image");
    // Text-only nested bindings keep their log-only spill path.
    if exec.parent.is_some() && !has_images {
        return decision;
    }
    let label = if exec.parent.is_none() { "result" } else { "dispatch" };
    let Some(retained) = bound(env, exec, &content, &exec.name, &exec.call_id, label).await else {
        return decision;
    };
    let mut contexts = additional_contexts.clone();
    if exec.parent.is_some()
        && !result.is_error
        && has_images
        && !retained.iter().any(|block| block["type"] == "image")
    {
        contexts.push(ptc_mode_message(retained.clone()));
    }
    PostToolDecision::Accept {
        content: Some(retained),
        value: None,
        additional_contexts: contexts,
    }
}

/// The continuation a post-execute listener calls (seam shape).
pub type PostExecuteNext = Box<dyn FnOnce() -> BoxFuture<'static, Result<PostToolDecision, String>> + Send>;

/// The waterfall listener the registry registers with `prepend`.
pub fn listener(
    env: PolicyEnv,
) -> impl Fn(Arc<ToolExecution>, Arc<ToolOutcome>, PostExecuteNext) -> BoxFuture<'static, Result<PostToolDecision, String>>
       + Send
       + Sync {
    move |exec, result, next| {
        let env = env.clone();
        Box::pin(async move {
            let decision = next().await?;
            Ok(post_execute(&env, &exec, &result, decision).await)
        })
    }
}

/// The policy environment of `ctx` for a validated cap.
pub fn env(ctx: &Context, max_tokens: u64) -> PolicyEnv {
    let lookup = ctx.clone();
    let warn = ctx.clone();
    PolicyEnv {
        max_tokens,
        spill_store: Arc::new(move || super::spill_store(&lookup)),
        warn: Arc::new(move |message| warn.warn(message)),
    }
}

/// `apply` of `@deepseek-ai/dsh-spill-policy`: validates the cap. The
/// listener is wired when the tools registry dispatches
/// `tools/post-execute` (spine ask 20); see the module note.
pub fn apply(ctx: &Context, config: Value) -> Result<(), String> {
    let Some(cap) = parse_config(&config)? else {
        return Ok(());
    };
    let _ = env(ctx, cap);
    Ok(())
}
