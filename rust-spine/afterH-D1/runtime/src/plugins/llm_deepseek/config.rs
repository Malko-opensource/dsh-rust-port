//! packages/llm/llm-deepseek/src/{config,models,defaults,model-info,listing-config}.ts: the
//! one explicit resolve step from raw route settings to validated connection facts, the
//! built-in catalog, and the model capabilities an operation reports.
use crate::plugin_host::registries::llm::{ModelInfo, ReasoningInfo};
use crate::scalar_declarations::port_time_source_dde61db91d08::C_MAX_TIMER_DELAY_MS;
use crate::scalar_ops::{number_text, safe_integer};
use reqwest::Url;
use serde_json::{json, Map, Value};

/// `PUBLIC_BASE_URL`: the public API default.
pub const PUBLIC_BASE_URL: &str = "https://api.deepseek.com/anthropic";
const BASE_URL_ENV: &str = "DEEPSEEK_BASE_URL";

pub const MAX_IMAGE_BYTES: f64 = 32.0 * 1024.0 * 1024.0;
pub const DEFAULT_STREAM_IDLE_TIMEOUT_MS: f64 = 300_000.0;
pub const DEFAULT_CONTEXT_WINDOW: f64 = 1_000_000.0;
pub const DEFAULT_MAX_TOKENS: f64 = 256_000.0;
pub const DEFAULT_MAX_INLINE_REQUEST_IMAGE_BYTES: f64 = 20.0 * 1024.0 * 1024.0;
pub const DEFAULT_IMAGE_OFFLOAD_BYTE_QUANTUM: f64 = 64.0 * 1024.0 * 1024.0;
pub const DEFAULT_INLINE_IMAGE_OFFLOAD_BYTE_QUANTUM: f64 = 10.0 * 1024.0 * 1024.0;
pub const DEFAULT_IMAGE_OFFLOAD_COUNT_QUANTUM: f64 = 20.0;
pub const DEFAULT_FILE_EXPIRY_SECONDS: f64 = 7.0 * 24.0 * 60.0 * 60.0;
pub const DEFAULT_FILE_REFRESH_MARGIN_SECONDS: f64 = 60.0 * 60.0;
pub const DEFAULT_FILE_QUOTA_CLEANUP_BATCH: f64 = 100.0;
pub const MAX_FILE_UPLOAD_CONCURRENCY: f64 = 3.0;
pub const MAX_FILE_UPLOAD_RETRIES: f64 = 2.0;
pub const DEFAULT_FILE_UPLOAD_RETRY_DELAY_MS: f64 = 500.0;
pub const DEFAULT_FILES_API_TIMEOUT_MS: f64 = 20_000.0;
/// request-pricing.ts.
pub const DEFAULT_MAX_REQUEST_FILES_BYTES: f64 = 128.0 * 1024.0 * 1024.0;
pub const DEFAULT_MAX_IMAGES_PER_REQUEST: f64 = 600.0;
pub const DEFAULT_REQUEST_IMAGE_TARGET_BYTES: f64 = 2.0 * 1024.0 * 1024.0;
/// listing-config.ts.
pub const DEFAULT_MODELS_TIMEOUT_MS: f64 = 5_000.0;
pub const DEFAULT_MODELS_MAX_AGE_MS: f64 = 600_000.0;

const OFFICIAL_CONTEXT_WINDOW: u64 = 1_048_576;

/// `DeepSeekCatalogModel`. Field order is the original's resolved-entry order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CatalogModel {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub context_window: Option<f64>,
    pub max_tokens: Option<f64>,
    pub system_prompt_update: Option<String>,
    pub tool_update: Option<String>,
    pub input_modalities: Option<Vec<String>>,
    /// A positive integer, or `"low"`.
    pub image_pixel_budget: Option<Value>,
    pub image_target_bytes: Option<f64>,
}

fn num(value: f64) -> Value {
    serde_json::from_str(&number_text(value)).unwrap_or(Value::Null)
}

impl CatalogModel {
    /// The entry as the original's JSON object (declared fields only).
    pub fn to_json(&self) -> Value {
        let mut out = Map::new();
        out.insert("id".into(), self.id.clone().into());
        let mut text = |key: &str, value: &Option<String>| {
            if let Some(value) = value {
                out.insert(key.into(), value.clone().into());
            }
        };
        text("name", &self.name);
        text("description", &self.description);
        if let Some(value) = self.context_window {
            out.insert("contextWindow".into(), num(value));
        }
        if let Some(value) = self.max_tokens {
            out.insert("maxTokens".into(), num(value));
        }
        if let Some(value) = &self.system_prompt_update {
            out.insert("systemPromptUpdate".into(), value.clone().into());
        }
        if let Some(value) = &self.tool_update {
            out.insert("toolUpdate".into(), value.clone().into());
        }
        if let Some(value) = &self.input_modalities {
            out.insert("inputModalities".into(), json!(value));
        }
        if let Some(value) = &self.image_pixel_budget {
            out.insert("imagePixelBudget".into(), value.clone());
        }
        if let Some(value) = self.image_target_bytes {
            out.insert("imageTargetBytes".into(), num(value));
        }
        Value::Object(out)
    }

    /// Read one catalog entry or override object; type errors name the field.
    pub fn from_json(value: &Value, owner: &str) -> Result<Self, String> {
        let fields = value.as_object().ok_or_else(|| format!("{owner}: catalog model entries must be objects"))?;
        let text = |key: &str| -> Result<Option<String>, String> {
            match fields.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::String(text)) => Ok(Some(text.clone())),
                Some(_) => Err(format!("{owner}: catalog model {key} must be a string")),
            }
        };
        let number = |key: &str| -> Result<Option<f64>, String> {
            match fields.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::Number(number)) => Ok(number.as_f64()),
                Some(_) => Err(format!("{owner}: catalog model {key} must be a number")),
            }
        };
        let modalities = match fields.get("inputModalities") {
            None | Some(Value::Null) => None,
            Some(Value::Array(items)) => Some(
                items
                    .iter()
                    .map(|item| item.as_str().map(str::to_owned))
                    .collect::<Option<Vec<_>>>()
                    .ok_or_else(|| format!("{owner}: catalog model inputModalities must contain only \"text\" and \"image\""))?,
            ),
            Some(_) => return Err(format!("{owner}: catalog model inputModalities must be an array")),
        };
        if fields.contains_key("imageDetail") {
            return Err("llm-deepseek: catalog model imageDetail is no longer supported; use imagePixelBudget".into());
        }
        if fields.contains_key("imageMaxBytes") {
            return Err("llm-deepseek: replace model imageMaxBytes with imageTargetBytes for the encoded-byte target".into());
        }
        Ok(Self {
            id: text("id")?.unwrap_or_default(),
            name: text("name")?,
            description: text("description")?,
            context_window: number("contextWindow")?,
            max_tokens: number("maxTokens")?,
            system_prompt_update: text("systemPromptUpdate")?,
            tool_update: text("toolUpdate")?,
            input_modalities: modalities,
            image_pixel_budget: fields.get("imagePixelBudget").filter(|value| !value.is_null()).cloned(),
            image_target_bytes: number("imageTargetBytes")?,
        })
    }
}

/// `DEFAULT_MODELS` (models.ts).
pub fn default_models() -> Vec<CatalogModel> {
    vec![
        CatalogModel {
            id: "deepseek-flash".into(),
            name: Some("DeepSeek-V4.1-Flash".into()),
            context_window: Some(OFFICIAL_CONTEXT_WINDOW as f64),
            input_modalities: Some(vec!["text".into(), "image".into()]),
            system_prompt_update: Some("in-history".into()),
            tool_update: Some("addition-only".into()),
            ..CatalogModel::default()
        },
        CatalogModel {
            id: "deepseek-v4-pro".into(),
            name: Some("DeepSeek-V4-Pro".into()),
            description: Some("Stronger agentic coding, knowledge, and difficult reasoning; suited to complex or quality-critical tasks at higher cost.".into()),
            context_window: Some(OFFICIAL_CONTEXT_WINDOW as f64),
            ..CatalogModel::default()
        },
    ]
}

/// `DeepSeekConnectionOptions` / `ResolvedDeepSeekOptions`.
#[derive(Clone, Debug, PartialEq)]
pub struct Connection {
    pub base_url: String,
    /// `defaults.thinking`.
    pub thinking: Option<String>,
    /// `defaults.reasoningEffort`.
    pub reasoning_effort: Option<String>,
    pub max_tokens: f64,
    pub default_context_window: f64,
    pub models: Vec<CatalogModel>,
    pub stream_idle_timeout_ms: f64,
    pub max_request_files_bytes: f64,
    pub max_inline_request_image_bytes: f64,
    pub max_images_per_request: f64,
    pub image_offload_byte_quantum: f64,
    pub inline_image_offload_byte_quantum: f64,
    pub image_offload_count_quantum: f64,
    pub files_api_timeout_ms: f64,
    /// `filePolicy`, as the original's object.
    pub file_policy: Value,
    /// `retryPolicy`: the resolved policy object.
    pub retry_policy: Value,
}

fn is_integer(value: f64) -> bool {
    value.is_finite() && value.fract() == 0.0
}

/// Read an option, treating `null` as absent; a non-number is the field's range failure.
fn option(config: &Value, key: &str) -> Result<Option<f64>, ()> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(number)) => Ok(number.as_f64()),
        Some(_) => Err(()),
    }
}

fn text_option(config: &Value, key: &str) -> Result<Option<String>, String> {
    match config.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("llm-deepseek: {key} must be a string")),
    }
}

/// `resolveModels(models)`.
pub fn resolve_models(models: Option<&[CatalogModel]>) -> Result<Vec<CatalogModel>, String> {
    let defaults;
    let models = match models {
        Some(models) => models,
        None => {
            defaults = default_models();
            &defaults
        }
    };
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for model in models {
        let id = &model.id;
        if id.is_empty() {
            return Err("llm-deepseek: catalog model ids must be non-empty".into());
        }
        if model.name.as_deref() == Some("") {
            return Err(format!("llm-deepseek: catalog model \"{id}\" has an empty name"));
        }
        if model.context_window.is_some_and(|value| !is_integer(value) || value <= 0.0) {
            return Err(format!("llm-deepseek: catalog model \"{id}\" contextWindow must be a positive integer"));
        }
        if model.max_tokens.is_some_and(|value| !is_integer(value) || value <= 0.0) {
            return Err(format!("llm-deepseek: catalog model \"{id}\" maxTokens must be a positive integer"));
        }
        let modalities = model.input_modalities.clone().unwrap_or_else(|| vec!["text".into()]);
        if modalities.is_empty() {
            return Err(format!("llm-deepseek: catalog model \"{id}\" inputModalities must not be empty"));
        }
        if modalities.iter().any(|modality| modality != "text" && modality != "image") {
            return Err(format!("llm-deepseek: catalog model \"{id}\" inputModalities must contain only \"text\" and \"image\""));
        }
        if modalities.iter().enumerate().any(|(index, item)| modalities[..index].contains(item)) {
            return Err(format!("llm-deepseek: catalog model \"{id}\" inputModalities must not contain duplicates"));
        }
        let has_image = modalities.iter().any(|modality| modality == "image");
        if !has_image && (model.image_pixel_budget.is_some() || model.image_target_bytes.is_some()) {
            return Err(format!("llm-deepseek: text-only catalog model \"{id}\" cannot declare image request limits"));
        }
        if let Some(budget) = &model.image_pixel_budget {
            let valid = budget.as_str() == Some("low") || budget.as_f64().is_some_and(|value| safe_integer(value) && value > 0.0);
            if !valid {
                return Err(format!("llm-deepseek: catalog model \"{id}\" imagePixelBudget must be \"low\" or a positive safe integer"));
            }
        }
        if model.image_target_bytes.is_some_and(|value| !safe_integer(value) || value <= 0.0 || value > MAX_IMAGE_BYTES) {
            return Err(format!("llm-deepseek: catalog model \"{id}\" imageTargetBytes must be a positive safe integer no greater than 32 MiB"));
        }
        if model.system_prompt_update.as_deref().is_some_and(|value| value != "in-history") {
            return Err(format!("llm-deepseek: catalog model \"{id}\" systemPromptUpdate must be \"in-history\" when present"));
        }
        if model.tool_update.as_deref().is_some_and(|value| value != "in-history" && value != "addition-only") {
            return Err(format!("llm-deepseek: catalog model \"{id}\" toolUpdate must be \"in-history\" or \"addition-only\" when present"));
        }
        if !seen.insert(id.clone()) {
            return Err(format!("llm-deepseek: duplicate catalog model \"{id}\""));
        }
        out.push(CatalogModel {
            input_modalities: Some(modalities),
            image_pixel_budget: if has_image { model.image_pixel_budget.clone() } else { None },
            image_target_bytes: if has_image {
                Some(model.image_target_bytes.unwrap_or(DEFAULT_REQUEST_IMAGE_TARGET_BYTES))
            } else {
                None
            },
            ..model.clone()
        });
    }
    Ok(out)
}

/// `isBuiltInCatalog(models)`.
pub fn is_built_in_catalog(models: &[CatalogModel]) -> bool {
    resolve_models(None).is_ok_and(|built_in| built_in == models)
}

/// Read the `models` option as catalog entries.
pub fn models_option(config: &Value) -> Result<Option<Vec<CatalogModel>>, String> {
    match config.get("models") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(items)) => {
            items.iter().map(|item| CatalogModel::from_json(item, "llm-deepseek")).collect::<Result<Vec<_>, _>>().map(Some)
        }
        Some(_) => Err("llm-deepseek: models must be an array".into()),
    }
}

/// `resolveAdapterOptions(config, environment)`: `config` is the plain options object
/// (`null` fields read as absent); `base_url_env` is `$DEEPSEEK_BASE_URL` from the launch
/// environment.
pub fn resolve_adapter_options(config: &Value, base_url_env: Option<&str>) -> Result<Connection, String> {
    if config.get("protocol").is_some() {
        return Err("llm-deepseek: protocol is not configurable; remove it and use a Messages-compatible baseURL".into());
    }
    let thinking = text_option(config, "thinking")?;
    let reasoning_effort = text_option(config, "reasoningEffort")?;
    if let Some(value) = &thinking {
        if value != "enabled" && value != "disabled" {
            return Err("llm-deepseek: thinking must be \"enabled\" or \"disabled\"".into());
        }
    }
    if let Some(value) = &reasoning_effort {
        if !matches!(value.as_str(), "off" | "low" | "high" | "max") {
            return Err("llm-deepseek: reasoningEffort must be \"off\", \"low\", \"high\" or \"max\"".into());
        }
    }
    if thinking.as_deref() == Some("disabled") && reasoning_effort.as_deref().is_some_and(|effort| effort != "off") {
        return Err("llm-deepseek: only reasoningEffort \"off\" can be configured when thinking is disabled".into());
    }
    let limit = |key: &str, default: f64, valid: &dyn Fn(f64) -> bool, message: String| -> Result<f64, String> {
        let value = option(config, key).map_err(|()| message.clone())?.unwrap_or(default);
        if valid(value) {
            Ok(value)
        } else {
            Err(message)
        }
    };
    let positive_integer = |value: f64| is_integer(value) && value > 0.0;
    let positive_safe = |value: f64| safe_integer(value) && value > 0.0;
    let timer = |value: f64| value.is_finite() && value > 0.0 && value <= C_MAX_TIMER_DELAY_MS;
    let max_timer = number_text(C_MAX_TIMER_DELAY_MS);
    let default_context_window = limit(
        "defaultContextWindow",
        DEFAULT_CONTEXT_WINDOW,
        &positive_integer,
        "llm-deepseek: defaultContextWindow must be a positive integer".into(),
    )?;
    let max_tokens = limit("maxTokens", DEFAULT_MAX_TOKENS, &positive_safe, "llm-deepseek: maxTokens must be a positive safe integer".into())?;
    let stream_idle_timeout_ms = limit(
        "streamIdleTimeoutMs",
        DEFAULT_STREAM_IDLE_TIMEOUT_MS,
        &timer,
        format!("llm-deepseek: streamIdleTimeoutMs must be a positive finite number no greater than {max_timer}"),
    )?;
    let safe = |key: &str, default: f64| {
        limit(key, default, &positive_safe, format!("llm-deepseek: {key} must be a positive safe integer"))
    };
    let max_request_files_bytes = safe("maxRequestFilesBytes", DEFAULT_MAX_REQUEST_FILES_BYTES)?;
    let max_inline_request_image_bytes = safe("maxInlineRequestImageBytes", DEFAULT_MAX_INLINE_REQUEST_IMAGE_BYTES)?;
    let max_images_per_request = safe("maxImagesPerRequest", DEFAULT_MAX_IMAGES_PER_REQUEST)?;
    let image_offload_byte_quantum = safe("imageOffloadByteQuantum", DEFAULT_IMAGE_OFFLOAD_BYTE_QUANTUM)?;
    if image_offload_byte_quantum > max_request_files_bytes {
        return Err("llm-deepseek: imageOffloadByteQuantum must not exceed maxRequestFilesBytes".into());
    }
    let inline_image_offload_byte_quantum = safe("inlineImageOffloadByteQuantum", DEFAULT_INLINE_IMAGE_OFFLOAD_BYTE_QUANTUM)?;
    if inline_image_offload_byte_quantum > max_inline_request_image_bytes {
        return Err("llm-deepseek: inlineImageOffloadByteQuantum must not exceed maxInlineRequestImageBytes".into());
    }
    let image_offload_count_quantum = safe("imageOffloadCountQuantum", DEFAULT_IMAGE_OFFLOAD_COUNT_QUANTUM)?;
    if image_offload_count_quantum > max_images_per_request {
        return Err("llm-deepseek: imageOffloadCountQuantum must not exceed maxImagesPerRequest".into());
    }
    let upload_concurrency = limit(
        "fileUploadConcurrency",
        MAX_FILE_UPLOAD_CONCURRENCY,
        &|value| is_integer(value) && (1.0..=MAX_FILE_UPLOAD_CONCURRENCY).contains(&value),
        "llm-deepseek: fileUploadConcurrency must be an integer from 1 through 3".into(),
    )?;
    let upload_retries = limit(
        "fileUploadMaxRetries",
        MAX_FILE_UPLOAD_RETRIES,
        &|value| is_integer(value) && (0.0..=MAX_FILE_UPLOAD_RETRIES).contains(&value),
        "llm-deepseek: fileUploadMaxRetries must be an integer from 0 through 2".into(),
    )?;
    let upload_delay = limit(
        "fileUploadRetryDelayMs",
        DEFAULT_FILE_UPLOAD_RETRY_DELAY_MS,
        &|value| is_integer(value) && value >= 1.0 && value <= C_MAX_TIMER_DELAY_MS,
        format!("llm-deepseek: fileUploadRetryDelayMs must be an integer from 1 through {max_timer}"),
    )?;
    let files_api_timeout_ms = limit(
        "filesApiTimeoutMs",
        DEFAULT_FILES_API_TIMEOUT_MS,
        &timer,
        format!("llm-deepseek: filesApiTimeoutMs must be a positive finite number no greater than {max_timer}"),
    )?;
    let expiry = limit(
        "fileExpiresAfterSeconds",
        DEFAULT_FILE_EXPIRY_SECONDS,
        &|value| safe_integer(value) && (3_600.0..=2_592_000.0).contains(&value),
        "llm-deepseek: fileExpiresAfterSeconds must be an integer from 3600 through 2592000".into(),
    )?;
    let margin = limit(
        "fileRefreshMarginSeconds",
        DEFAULT_FILE_REFRESH_MARGIN_SECONDS,
        &|value| safe_integer(value) && value >= 0.0 && value < expiry,
        "llm-deepseek: fileRefreshMarginSeconds must be a non-negative integer below fileExpiresAfterSeconds".into(),
    )?;
    let cleanup = limit(
        "fileQuotaCleanupBatch",
        DEFAULT_FILE_QUOTA_CLEANUP_BATCH,
        &|value| safe_integer(value) && (1.0..=1_000.0).contains(&value),
        "llm-deepseek: fileQuotaCleanupBatch must be an integer from 1 through 1000".into(),
    )?;
    let base_url = text_option(config, "baseURL")?
        .or_else(|| base_url_env.map(str::to_owned))
        .unwrap_or_else(|| PUBLIC_BASE_URL.to_owned());
    let parsed = Url::parse(&base_url).map_err(|_| "TypeError: Invalid URL".to_owned())?;
    if !matches!(parsed.scheme(), "http" | "https")
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some_and(|query| !query.is_empty())
        || parsed.fragment().is_some_and(|fragment| !fragment.is_empty())
    {
        return Err("llm-deepseek: Messages baseURL must be an HTTP(S) root without credentials, query, or fragment".into());
    }
    let models = resolve_models(models_option(config)?.as_deref())?;
    let retry = match config.get("retryPolicy") {
        None | Some(Value::Null) => None,
        Some(policy) => Some(policy.clone()),
    };
    let retry_policy = js_numbers(crate::llm_retry::Policy::resolve(retry)?.to_json());
    Ok(Connection {
        base_url,
        thinking,
        reasoning_effort,
        max_tokens,
        default_context_window,
        models,
        stream_idle_timeout_ms,
        max_request_files_bytes,
        max_inline_request_image_bytes,
        max_images_per_request,
        image_offload_byte_quantum,
        inline_image_offload_byte_quantum,
        image_offload_count_quantum,
        files_api_timeout_ms,
        file_policy: json!({
            "uploadConcurrency": num(upload_concurrency),
            "uploadTimeoutMs": num(files_api_timeout_ms),
            "expiresAfterSeconds": num(expiry),
            "refreshMarginSeconds": num(margin),
            "quotaCleanupBatch": num(cleanup),
            "uploadMaxRetries": num(upload_retries),
            "uploadRetryDelayMs": num(upload_delay),
        }),
        retry_policy,
    })
}

/// Re-render every number as JavaScript prints it (`500.0` is `500`).
pub fn js_numbers(value: Value) -> Value {
    match value {
        Value::Number(number) => number.as_f64().map_or(Value::Number(number), num),
        Value::Array(items) => Value::Array(items.into_iter().map(js_numbers).collect()),
        Value::Object(fields) => Value::Object(fields.into_iter().map(|(k, v)| (k, js_numbers(v))).collect()),
        other => other,
    }
}

/// The `DEEPSEEK_BASE_URL` value of the launch environment.
pub fn base_url_env(ctx: &crate::plugin_host::Context) -> Option<String> {
    crate::plugins::credentials::launch_environment_of(ctx).get(BASE_URL_ENV).map(|entry| entry.value.to_owned())
}

/// `ListingSettings`: the listing endpoint and cache timing of one generation.
#[derive(Clone, Debug, PartialEq)]
pub struct ListingSettings {
    pub url: String,
    pub timeout_ms: f64,
    pub max_age_ms: f64,
}

/// `resolveListingTiming(options, owner)`: `(timeoutMs, maxAgeMs)`.
pub fn resolve_listing_timing(config: &Value, owner: &str) -> Result<(f64, f64), String> {
    let max_timer = number_text(C_MAX_TIMER_DELAY_MS);
    let timeout_message = format!("{owner}: modelsTimeoutMs must be a positive finite number no greater than {max_timer}");
    let age_message = format!("{owner}: modelsMaxAgeMs must be a non-negative safe integer");
    let timeout = option(config, "modelsTimeoutMs").map_err(|()| timeout_message.clone())?.unwrap_or(DEFAULT_MODELS_TIMEOUT_MS);
    if !timeout.is_finite() || timeout <= 0.0 || timeout > C_MAX_TIMER_DELAY_MS {
        return Err(timeout_message);
    }
    let age = option(config, "modelsMaxAgeMs").map_err(|()| age_message.clone())?.unwrap_or(DEFAULT_MODELS_MAX_AGE_MS);
    if !safe_integer(age) || age < 0.0 {
        return Err(age_message);
    }
    Ok((timeout, age))
}

/// `modelListingURL(baseURL)`: `/models` at the origin of `baseURL`.
pub fn model_listing_url(base_url: &str) -> Result<String, String> {
    let url = Url::parse(base_url).map_err(|_| "TypeError: Invalid URL".to_owned())?;
    Ok(format!("{}/models", url.origin().ascii_serialization()))
}

const EFFORTS: [(&str, &str, &str); 4] = [
    ("off", "Off", "Use for simple tasks that do not need reasoning."),
    ("low", "Low", "Prefer for routine or latency-sensitive tasks."),
    ("high", "High", "The default balance for most tasks."),
    ("max", "Max", "Reserve for the hardest quality-first tasks."),
];

/// `catalogModelInfo(provider, model, badge)`: one selector entry.
pub fn catalog_model_info(provider: &str, model: &CatalogModel, badge: Option<&Value>) -> Value {
    let mut out = Map::new();
    out.insert("provider".into(), provider.into());
    out.insert("id".into(), model.id.clone().into());
    out.insert("name".into(), model.name.clone().unwrap_or_else(|| model.id.clone()).into());
    if let Some(description) = &model.description {
        out.insert("description".into(), description.clone().into());
    }
    out.insert("inputModalities".into(), json!(model.input_modalities.clone().unwrap_or_else(|| vec!["text".into()])));
    if let Some(badge) = badge {
        out.insert("badge".into(), badge.clone());
    }
    Value::Object(out)
}

/// The `reasoning` object of `modelInfo` (efforts with names and descriptions).
pub fn reasoning_json(connection: &Connection) -> Value {
    let (efforts, default) = reasoning_of(connection);
    let listed: Vec<Value> = EFFORTS
        .iter()
        .filter(|(id, _, _)| efforts.contains(&(*id).to_owned()))
        .map(|(id, name, description)| json!({"id": id, "name": name, "description": description}))
        .collect();
    json!({"efforts": listed, "defaultEffort": default})
}

fn reasoning_of(connection: &Connection) -> (Vec<String>, String) {
    if connection.thinking.as_deref() == Some("disabled") {
        return (vec!["off".into()], "off".into());
    }
    let default = match connection.reasoning_effort.as_deref() {
        Some(effort @ ("off" | "low" | "max")) => effort,
        _ => "high",
    };
    (EFFORTS.iter().map(|(id, _, _)| (*id).to_owned()).collect(), default.to_owned())
}

/// `modelInfo(connection, provider, model)` as the resolved-model JSON object.
pub fn model_info_json(connection: &Connection, provider: &str, model: &str) -> Value {
    let configured = connection.models.iter().find(|entry| entry.id == model);
    let mut out = match configured {
        None => json!({"provider": provider, "id": model, "name": model, "inputModalities": ["text"]}),
        Some(entry) => catalog_model_info(provider, entry, None),
    };
    let window = configured.and_then(|entry| entry.context_window).unwrap_or(connection.default_context_window);
    out["context"] = json!({"contextWindow": num(window)});
    out["defaultMaxTokens"] = num(configured.and_then(|entry| entry.max_tokens).unwrap_or(connection.max_tokens));
    if let Some(update) = configured.and_then(|entry| entry.system_prompt_update.clone()) {
        out["systemPromptUpdate"] = update.into();
    }
    if let Some(update) = configured.and_then(|entry| entry.tool_update.clone()) {
        out["toolUpdate"] = update.into();
    }
    out["reasoning"] = reasoning_json(connection);
    out
}

/// `modelInfo` in the registry's [`ModelInfo`] form, with the connection's retry policy.
pub fn model_info(connection: &Connection, model: &str) -> ModelInfo {
    let configured = connection.models.iter().find(|entry| entry.id == model);
    let (efforts, default) = reasoning_of(connection);
    ModelInfo {
        context_window: Some(
            configured.and_then(|entry| entry.context_window).unwrap_or(connection.default_context_window) as u64,
        ),
        tool_update: configured.and_then(|entry| entry.tool_update.clone()),
        system_updates_in_history: configured.is_some_and(|entry| entry.system_prompt_update.is_some()),
        defaults: json!({"maxTokens": true, "reasoningEffort": true}),
        retry_policy: Some(connection.retry_policy.clone()),
        input_modalities: Some(
            configured.and_then(|entry| entry.input_modalities.clone()).unwrap_or_else(|| vec!["text".into()]),
        ),
        default_max_tokens: Some(configured.and_then(|entry| entry.max_tokens).unwrap_or(connection.max_tokens) as u64),
        reasoning: Some(ReasoningInfo { efforts, default_effort: Some(default) }),
    }
}

#[cfg(test)]
#[path = "config_tests.rs"]
pub(crate) mod tests;
