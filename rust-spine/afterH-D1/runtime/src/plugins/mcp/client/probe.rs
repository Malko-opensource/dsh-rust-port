//! One-shot server probe (probe.ts): connect, read the server identity,
//! list tools, close. Nothing registers and no `serverName` is reserved.
use super::config::Config;
use super::connection::now_ms;
use super::generation::Generation;
use super::templates::Binding;
use crate::plugin_host::Context;
use crate::plugins::mcp::wire::client::{Client, ClientOptions, RequestOptions};
use crate::plugins::mcp::wire::error::ErrorValue;
use crate::plugins::mcp::wire::signal::AbortSignal;
use serde_json::{json, Value};
use std::sync::Arc;

/// `McpProbeOptions`.
#[derive(Clone, Default)]
pub struct ProbeOptions {
    pub timeout_ms: Option<f64>,
    pub max_pages: Option<f64>,
    pub max_tool_names: Option<f64>,
    pub signal: Option<AbortSignal>,
}

const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

fn safe_positive(value: f64) -> bool {
    value.fract() == 0.0 && value.abs() <= MAX_SAFE_INTEGER && value >= 1.0
}

/// `probeServer(ctx, config, options)`: the outcome as the JSON the
/// original returns (`McpProbeResult`).
pub async fn probe_server(ctx: &Context, config: &Config, options: ProbeOptions) -> Result<Value, ErrorValue> {
    let timeout_ms = options.timeout_ms.unwrap_or(10_000.0);
    let max_pages = options.max_pages.unwrap_or(16.0);
    let max_tool_names = options.max_tool_names.unwrap_or(512.0);
    let type_error = |message: &str| ErrorValue::named("TypeError", message, crate::plugins::mcp::wire::error::ErrorKind::Plain);
    if !timeout_ms.is_finite() || timeout_ms <= 0.0 {
        return Err(type_error("probeServer: timeoutMs must be a positive finite number"));
    }
    if !safe_positive(max_pages) {
        return Err(type_error("probeServer: maxPages must be a positive safe integer"));
    }
    if !safe_positive(max_tool_names) {
        return Err(type_error("probeServer: maxToolNames must be a positive safe integer"));
    }
    let started_at = now_ms();
    let remaining = move || timeout_ms - (now_ms() - started_at);
    let binding = Binding::new(ctx, config)?;
    let client = Client::new(ClientOptions {
        name: "dsh-mcp-probe".into(),
        version: "0.0.1".into(),
        tools_changed: None,
    });
    let diagnostic_binding = binding.clone();
    let generation = Generation::new(
        client.clone(),
        config.close_timeout_ms,
        Arc::new(move |error| diagnostic_binding.diagnostic(error, "cleanup")),
    );
    // The caller's abort closes the generation; the listener is released
    // when the probe settles (`finally` removes it upstream).
    let settled = AbortSignal::new();
    if let Some(signal) = &options.signal {
        let generation = generation.clone();
        let signal = signal.clone();
        let settled = settled.clone();
        crate::plugins::mcp::wire::runtime::spawn(async move {
            tokio::select! {
                _ = signal.wait() => {
                    generation.close(None).await;
                }
                _ = settled.wait() => {}
            }
        });
    }
    let mut stage = "connect";
    let outcome: Result<Value, ErrorValue> = async {
        let resolve = binding.clone();
        let resolved = generation
            .run(move |signal| async move { resolve.resolve(&signal).await }, Some(remaining()))
            .await?;
        generation.connect(&resolved, Some(remaining())).await?;
        let identity = client.server_version();
        stage = "list";
        let mut names: Vec<Value> = Vec::new();
        let mut truncated = false;
        let mut cursor: Option<String> = None;
        if client.server_capabilities().and_then(|caps| caps.get("tools").cloned()).is_some() {
            let pages = max_pages as u64;
            for page in 0..pages {
                let listing = client.clone();
                let params = cursor.clone().map(|cursor| json!({"cursor": cursor}));
                let response = generation
                    .run(
                        move |signal| async move {
                            listing
                                .request(
                                    "tools/list",
                                    params,
                                    RequestOptions {
                                        timeout_ms: None,
                                        signal: Some(signal),
                                    },
                                )
                                .await
                        },
                        Some(remaining()),
                    )
                    .await?;
                for tool in response["tools"].as_array().cloned().unwrap_or_default() {
                    if names.len() as f64 >= max_tool_names {
                        truncated = true;
                        break;
                    }
                    names.push(tool["name"].clone());
                }
                cursor = response.get("nextCursor").and_then(Value::as_str).map(str::to_owned);
                if cursor.is_none() || truncated {
                    break;
                }
                if page == pages - 1 {
                    truncated = true;
                }
            }
        }
        let mut result = json!({"ok": true});
        if let Some(identity) = identity {
            result["serverInfo"] = json!({"name": identity["name"], "version": identity["version"]});
        }
        result["toolNames"] = Value::Array(names);
        result["truncated"] = json!(truncated);
        result["durationMs"] = crate::plugins::mcp::client::js_number(now_ms() - started_at);
        Ok(result)
    }
    .await;
    let mut result = match outcome {
        Ok(result) => result,
        Err(error) => {
            let message = if options.signal.as_ref().is_some_and(AbortSignal::aborted) {
                "probe aborted".to_owned()
            } else {
                binding.diagnostic(&error, stage)
            };
            json!({
                "ok": false,
                "stage": stage,
                "message": message,
                "durationMs": crate::plugins::mcp::client::js_number(now_ms() - started_at),
            })
        }
    };
    settled.abort(ErrorValue::plain("settled"));
    let closed = generation.close(None).await;
    if let (Some(object), Value::Object(close)) = (result.as_object_mut(), closed.to_json()) {
        object.extend(close);
    }
    Ok(result)
}
