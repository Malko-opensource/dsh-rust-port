//! Resolve the configured API-key route, captured model defaults, and request credentials.
use super::request_images::{Budget, PixelBudget, TargetPolicy};
use super::{
    http_contract, CredentialKind, MessagesClient, MessagesCredential, MessagesRoute,
    ProviderFailure, ToolDefinition,
};
use crate::wire_records::port_types_bff8ad47a5fd::T_ModelSelection;
use crate::{
    data_values::{Modules, Value as GeneratedValue},
    desktop_welcome::credentials::{self, Store},
    launch_environment::Snapshot,
    request_history::ToolUpdateMode,
    scalar_declarations::port_config_32f23aca552e::C_PUBLIC_BASE_URL,
    step_request::ResolvedStepRequest,
    wire::{MaybeMissing, WireNumber, WireText},
    wire_records::port_call_config_36dc490ab4d6::{
        T_LlmCallConfig, T_LlmCallConfigAdapterDefaults,
    },
};
use indexmap::IndexMap;
use reqwest::header::{HeaderMap, HeaderValue};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    sync::Arc,
    time::Duration,
};

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    #[serde(rename = "baseURL")]
    base_url: Option<String>,
    api_key_env: Option<String>,
    thinking: Option<Thinking>,
    reasoning_effort: Option<Effort>,
    default_context_window: Option<f64>,
    max_tokens: Option<f64>,
    stream_idle_timeout_ms: Option<f64>,
    retry_policy: Option<serde_json::Value>,
    models: Option<Vec<ModelOptions>>,
    max_request_files_bytes: Option<f64>,
    max_inline_request_image_bytes: Option<f64>,
    max_images_per_request: Option<f64>,
    image_offload_byte_quantum: Option<f64>,
    inline_image_offload_byte_quantum: Option<f64>,
    image_offload_count_quantum: Option<f64>,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Thinking {
    Enabled,
    Disabled,
}

#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Effort {
    Off,
    Low,
    High,
    Max,
}

impl Effort {
    fn name(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Low => "low",
            Self::High => "high",
            Self::Max => "max",
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ModelOptions {
    id: String,
    name: Option<String>,
    description: Option<String>,
    context_window: Option<f64>,
    max_tokens: Option<f64>,
    input_modalities: Option<Vec<Modality>>,
    system_prompt_update: Option<SystemUpdate>,
    tool_update: Option<ToolUpdate>,
    image_pixel_budget: Option<PixelBudget>,
    image_target_bytes: Option<f64>,
}

#[derive(Clone, Copy, Eq, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Modality {
    Text,
    Image,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum SystemUpdate {
    InHistory,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum ToolUpdate {
    InHistory,
    AdditionOnly,
}

struct Model {
    name: String,
    description: Option<String>,
    context_window: u64,
    max_tokens: Option<u64>,
    image_policy: Option<TargetPolicy>,
    system_updates: bool,
    tool_update: ToolUpdateMode,
}

pub struct DeepSeekApiKeyProvider {
    base_url: String,
    home: PathBuf,
    client: MessagesClient,
    reference: String,
    launch: Snapshot,
    store: Option<Arc<Store>>,
    models: IndexMap<String, Model>,
    default_model: crate::profile_default_model::AgentDefaultModel,
    default_context_window: u64,
    default_max_tokens: u64,
    default_effort: Effort,
    thinking_disabled: bool,
    image_budget: Budget,
    image_offload: bool,
    system_prompt: Option<crate::system_prompt::Config>,
    working_directory: Option<WireText>,
    local_files: Option<crate::live_agents::tools::LocalFiles>,
    retry_policy: crate::llm_retry::Policy,
    retry_enabled: bool,
}

pub struct ResolvedApiKeyCall<'a> {
    provider: &'a DeepSeekApiKeyProvider,
    config: T_LlmCallConfig,
    defaults: T_LlmCallConfigAdapterDefaults,
    context_window: WireNumber,
    route: MessagesRoute<'a>,
    image_policy: Option<TargetPolicy>,
    tool_update: ToolUpdateMode,
}

impl<'a> ResolvedApiKeyCall<'a> {
    pub fn client(&self) -> &'a MessagesClient {
        &self.provider.client
    }

    pub fn route(&self) -> &MessagesRoute<'a> {
        &self.route
    }

    pub fn accepts_images(&self) -> bool {
        self.image_policy.is_some()
    }

    pub(crate) fn image_settings(&self) -> Option<(TargetPolicy, Budget)> {
        self.image_policy
            .map(|policy| (policy, self.provider.image_budget))
    }

    pub fn credential(&self) -> Result<MessagesCredential, ProviderFailure> {
        self.provider.credential()
    }

    pub fn step_request<'b>(
        &'b self,
        tools: &'b [ToolDefinition<'b>],
        starts_series: bool,
    ) -> ResolvedStepRequest<'b> {
        ResolvedStepRequest {
            config: &self.config,
            defaults: &self.defaults,
            tools,
            context_window: Some(self.context_window),
            system_updates_in_history: self.route.system_updates_in_history,
            tool_update: self.tool_update,
            starts_series,
        }
    }
}

fn invalid(message: impl Into<String>) -> ProviderFailure {
    ProviderFailure::new("INVALID_REQUEST", message)
}

fn positive(value: f64, label: &str) -> Result<u64, ProviderFailure> {
    crate::session_files::format_count(value)
        .filter(|&count| count > 0)
        .ok_or_else(|| invalid(format!("DeepSeek {label} must be a positive safe integer")))
}

fn generated_defaults(modules: &mut Modules, key: &str) -> Result<f64, ProviderFailure> {
    let fields = modules
        .load("packages/llm/llm-deepseek/src/defaults.ts")
        .ok_or_else(|| invalid("Missing generated DeepSeek defaults"))?;
    match fields.get(key) {
        Some(GeneratedValue::Number(value)) => Ok(*value),
        _ => Err(invalid(format!("Missing generated DeepSeek default {key}"))),
    }
}

fn default_models(modules: &mut Modules) -> Result<Vec<ModelOptions>, ProviderFailure> {
    let exports = modules
        .load("packages/llm/llm-deepseek/src/models.ts")
        .ok_or_else(|| invalid("Missing generated DeepSeek model catalog"))?;
    let Some(GeneratedValue::Array(rows)) = exports.get("DEFAULT_MODELS") else {
        return Err(invalid("Missing generated DeepSeek model catalog"));
    };
    rows.borrow()
        .iter()
        .map(|entry| {
            let GeneratedValue::Object(entry) = entry else {
                return Err(invalid("Invalid generated DeepSeek model"));
            };
            let entry = entry.borrow();
            let get = |key: &str| entry.get(&key.encode_utf16().collect::<Vec<_>>());
            let text = |key| match get(key) {
                Some(GeneratedValue::Text(text)) => Some(String::from_utf16_lossy(text)),
                _ => None,
            };
            let number = |key| match get(key) {
                Some(GeneratedValue::Number(number)) => Some(*number),
                _ => None,
            };
            let input_modalities = match get("inputModalities") {
                Some(GeneratedValue::Array(values)) => Some(
                    values
                        .borrow()
                        .iter()
                        .map(|value| match value {
                            GeneratedValue::Text(text)
                                if text.iter().copied().eq("image".encode_utf16()) =>
                            {
                                Ok(Modality::Image)
                            }
                            GeneratedValue::Text(text)
                                if text.iter().copied().eq("text".encode_utf16()) =>
                            {
                                Ok(Modality::Text)
                            }
                            _ => Err(invalid("Invalid generated DeepSeek modality")),
                        })
                        .collect::<Result<_, _>>()?,
                ),
                _ => None,
            };
            Ok(ModelOptions {
                id: text("id")
                    .ok_or_else(|| invalid("Missing generated DeepSeek model identity"))?,
                name: text("name"),
                description: text("description"),
                context_window: number("contextWindow"),
                max_tokens: number("maxTokens"),
                input_modalities,
                image_pixel_budget: match number("imagePixelBudget") {
                    Some(value) => Some(PixelBudget::Pixels(value)),
                    None => text("imagePixelBudget")
                        .map(|value| serde_json::from_value(value.into()))
                        .transpose()
                        .map_err(|_| invalid("Invalid generated DeepSeek image detail setting"))?,
                },
                image_target_bytes: number("imageTargetBytes"),
                system_prompt_update: text("systemPromptUpdate")
                    .map(|value| serde_json::from_value(value.into()))
                    .transpose()
                    .map_err(|_| invalid("Invalid generated DeepSeek system update capability"))?,
                tool_update: text("toolUpdate")
                    .map(|value| serde_json::from_value(value.into()))
                    .transpose()
                    .map_err(|_| invalid("Invalid generated DeepSeek tool update capability"))?,
            })
        })
        .collect()
}

impl DeepSeekApiKeyProvider {
    pub(crate) fn mount(
        raw: &serde_json::Value,
        storage: Option<&serde_json::Value>,
        shared_store: Option<Arc<Store>>,
        home: &Path,
        launch: Snapshot,
    ) -> Result<Self, ProviderFailure> {
        let options: Config = if raw.is_null() {
            Config::default()
        } else {
            serde_json::from_value(raw.clone())
                .map_err(|_| invalid("Invalid DeepSeek API-key profile settings"))?
        };
        let reference = options
            .api_key_env
            .unwrap_or_else(|| "DEEPSEEK_API_KEY".into());
        if !credentials::valid_ref(&reference) {
            return Err(invalid("Invalid DeepSeek credential reference"));
        }
        let base_url = options
            .base_url
            .or_else(|| {
                launch
                    .get(http_contract::BASE_URL_ENV)
                    .map(|entry| entry.value.to_owned())
            })
            .unwrap_or_else(|| String::from_utf16_lossy(C_PUBLIC_BASE_URL));
        let mut modules = Modules::default();
        let generated_limit =
            |modules: &mut Modules, configured: Option<f64>, name: &str, key: &str| {
                positive(
                    configured.map_or_else(|| generated_defaults(modules, key), Ok)?,
                    name,
                )
            };
        let image_budget = Budget {
            raw_bytes: positive(
                options
                    .max_request_files_bytes
                    .unwrap_or(http_contract::C_DEFAULT_MAX_REQUEST_FILES_BYTES),
                "maxRequestFilesBytes",
            )?,
            inline_bytes: generated_limit(
                &mut modules,
                options.max_inline_request_image_bytes,
                "maxInlineRequestImageBytes",
                "DEFAULT_MAX_INLINE_REQUEST_IMAGE_BYTES",
            )?,
            images: positive(
                options
                    .max_images_per_request
                    .unwrap_or(http_contract::C_DEFAULT_MAX_IMAGES_PER_REQUEST),
                "maxImagesPerRequest",
            )?,
            raw_quantum: generated_limit(
                &mut modules,
                options.image_offload_byte_quantum,
                "imageOffloadByteQuantum",
                "DEFAULT_IMAGE_OFFLOAD_BYTE_QUANTUM",
            )?,
            inline_quantum: generated_limit(
                &mut modules,
                options.inline_image_offload_byte_quantum,
                "inlineImageOffloadByteQuantum",
                "DEFAULT_INLINE_IMAGE_OFFLOAD_BYTE_QUANTUM",
            )?,
            count_quantum: generated_limit(
                &mut modules,
                options.image_offload_count_quantum,
                "imageOffloadCountQuantum",
                "DEFAULT_IMAGE_OFFLOAD_COUNT_QUANTUM",
            )?,
            image_bytes: WireNumber::from_finite(generated_defaults(
                &mut modules,
                "MAX_IMAGE_BYTES",
            )?)
            .ok_or_else(|| invalid("Missing DeepSeek request image hard byte limit"))?,
        };
        for (quantum, limit, name, limit_name) in [
            (
                image_budget.raw_quantum,
                image_budget.raw_bytes,
                "imageOffloadByteQuantum",
                "maxRequestFilesBytes",
            ),
            (
                image_budget.inline_quantum,
                image_budget.inline_bytes,
                "inlineImageOffloadByteQuantum",
                "maxInlineRequestImageBytes",
            ),
            (
                image_budget.count_quantum,
                image_budget.images,
                "imageOffloadCountQuantum",
                "maxImagesPerRequest",
            ),
        ] {
            if quantum > limit {
                return Err(invalid(format!(
                    "DeepSeek {name} must not exceed {limit_name}"
                )));
            }
        }
        let retry_policy = crate::llm_retry::Policy::resolve(options.retry_policy).map_err(invalid)?;
        let idle_ms = options.stream_idle_timeout_ms.unwrap_or(generated_defaults(
            &mut modules,
            "DEFAULT_STREAM_IDLE_TIMEOUT_MS",
        )?);
        if !idle_ms.is_finite() || idle_ms <= 0.0 || idle_ms > i32::MAX as f64 {
            return Err(invalid("Invalid DeepSeek Messages idle timeout"));
        }
        let client = MessagesClient::new(
            &base_url,
            Duration::from_secs_f64(idle_ms / 1000.0).max(Duration::from_nanos(1)),
        )?;
        let default_context_window = positive(
            options
                .default_context_window
                .unwrap_or(generated_defaults(&mut modules, "DEFAULT_CONTEXT_WINDOW")?),
            "defaultContextWindow",
        )?;
        let default_max_tokens = positive(
            options
                .max_tokens
                .unwrap_or(generated_defaults(&mut modules, "DEFAULT_MAX_TOKENS")?),
            "maxTokens",
        )?;
        let thinking_disabled = matches!(options.thinking, Some(Thinking::Disabled));
        let default_effort = options.reasoning_effort.unwrap_or(if thinking_disabled {
            Effort::Off
        } else {
            Effort::High
        });
        if thinking_disabled && default_effort != Effort::Off {
            return Err(invalid(
                "DeepSeek permits only off reasoning when thinking is disabled",
            ));
        }
        let mut models = IndexMap::new();
        for options in options.models.unwrap_or(default_models(&mut modules)?) {
            if options.id.trim().is_empty() || models.contains_key(&options.id) {
                return Err(invalid(
                    "DeepSeek catalog contains an empty or duplicate model id",
                ));
            }
            let modalities = options
                .input_modalities
                .as_deref()
                .unwrap_or(&[Modality::Text]);
            if modalities.is_empty()
                || modalities
                    .iter()
                    .enumerate()
                    .any(|(index, item)| modalities[..index].contains(item))
            {
                return Err(invalid(
                    "DeepSeek catalog contains invalid model input modalities",
                ));
            }
            if !modalities.contains(&Modality::Image)
                && (options.image_pixel_budget.is_some() || options.image_target_bytes.is_some())
            {
                return Err(invalid(
                    "Text-only DeepSeek models cannot set image request options",
                ));
            }
            let pixel_budget = options
                .image_pixel_budget
                .map(|budget| {
                    positive(budget.number(), "imagePixelBudget").map(|pixels| pixels as f64)
                })
                .transpose()?;
            let target_bytes = positive(
                options
                    .image_target_bytes
                    .unwrap_or(http_contract::C_DEFAULT_REQUEST_IMAGE_TARGET_BYTES),
                "imageTargetBytes",
            )?;
            if target_bytes as f64 > image_budget.image_bytes.get() {
                return Err(invalid(
                    "DeepSeek imageTargetBytes exceeds the per-image byte limit",
                ));
            }
            let image_policy = modalities.contains(&Modality::Image).then(|| TargetPolicy {
                pixel_budget,
                target_bytes: WireNumber::from_finite(target_bytes as f64).unwrap(),
            });
            let name = options.name.unwrap_or_else(|| options.id.clone());
            models.insert(
                options.id,
                Model {
                    name,
                    description: options.description,
                    context_window: options
                        .context_window
                        .map(|value| positive(value, "model contextWindow"))
                        .transpose()?
                        .unwrap_or(default_context_window),
                    max_tokens: options
                        .max_tokens
                        .map(|value| positive(value, "model maxTokens"))
                        .transpose()?,
                    image_policy,
                    system_updates: options.system_prompt_update.is_some(),
                    tool_update: match options.tool_update {
                        Some(ToolUpdate::InHistory) => ToolUpdateMode::InHistory,
                        Some(ToolUpdate::AdditionOnly) => ToolUpdateMode::AdditionOnly,
                        None => ToolUpdateMode::Unsupported,
                    },
                },
            );
        }
        let store = match shared_store {
            Some(store) => Some(store),
            None => storage
                .map(|config| Store::mount(config, home).map(Arc::new))
                .transpose()
                .map_err(|_| {
                    ProviderFailure::new(
                        "INVALID_CREDENTIAL",
                        "Cannot load private DeepSeek credentials",
                    )
                })?,
        };
        Ok(Self {
            base_url,
            home: home.to_path_buf(),
            client,
            reference,
            launch,
            store,
            models,
            default_model: Default::default(),
            default_context_window,
            default_max_tokens,
            default_effort,
            thinking_disabled,
            image_budget,
            image_offload: false,
            system_prompt: None,
            working_directory: None,
            local_files: None,
            retry_policy,
            retry_enabled: false,
        })
    }

    pub(crate) fn user_id(&self) -> Arc<str> {
        super::anonymous_id::for_home(&self.home)
    }

    pub(crate) fn with_image_offload(mut self, enabled: bool) -> Self {
        self.image_offload = enabled;
        self
    }

    pub(crate) fn image_offload_enabled(&self) -> bool {
        self.image_offload
    }

    pub(crate) fn with_system_prompt(mut self, config: Option<crate::system_prompt::Config>) -> Self {
        self.system_prompt = config;
        self
    }

    pub(crate) fn with_working_directory(mut self, directory: Option<WireText>) -> Self {
        self.working_directory = directory;
        self
    }

    pub(crate) fn runtime_context<'a>(&'a self, original: Option<&'a WireText>) -> crate::runtime_context::Context<'a> {
        use crate::runtime_context::Context;
        match (&self.system_prompt, &self.working_directory) {
            (None, _) => Context::Disabled,
            (Some(_), None) => Context::Empty,
            (Some(_), Some(default)) => Context::WorkingDirectory { original, default },
        }
    }

    pub(crate) fn with_retry_enabled(mut self, enabled: bool) -> Self {
        self.retry_enabled = enabled;
        self
    }

    pub(crate) fn retry_policy(&self) -> Option<&crate::llm_retry::Policy> {
        self.retry_enabled.then_some(&self.retry_policy)
    }

    pub(crate) fn with_local_files(mut self, read: Option<crate::live_agents::tools::LocalFiles>) -> Self {
        self.local_files = read;
        self
    }

    pub(crate) fn local_files(&self) -> Option<&crate::live_agents::tools::LocalFiles> {
        self.local_files.as_ref()
    }

    pub(crate) fn assemble_system_prompt(
        &self,
        selection: &T_LlmCallConfig,
    ) -> Result<Option<crate::system_prompt::Presentation>, String> {
        let read = self.local_files().and_then(crate::live_agents::tools::LocalFiles::read_guidance);
        self.system_prompt.as_ref().map(|prompt| prompt.assemble(selection, read)).transpose()
    }

    pub(crate) fn with_default_model(
        mut self,
        model: crate::profile_default_model::AgentDefaultModel,
    ) -> Self {
        self.default_model = model;
        self
    }

    pub(crate) fn default_call_config(&self) -> Option<T_LlmCallConfig> {
        self.default_model.read(Self::call_config)
    }

    pub(crate) fn save_default_model(&self, selection: &T_ModelSelection) -> Result<(), String> {
        self.default_model.enqueue(selection)
    }

    pub async fn close_default_model_updates(&self) {
        self.default_model.close().await;
    }

    fn call_config(selection: &T_ModelSelection) -> T_LlmCallConfig {
        T_LlmCallConfig {
            f_provider: selection.f_provider.clone(),
            f_model: selection.f_model.clone(),
            f_reasoningEffort: match &selection.f_reasoningEffort {
                MaybeMissing::Missing => MaybeMissing::Missing,
                MaybeMissing::Present(value) => MaybeMissing::Present(value.clone().into()),
            },
            f_temperature: MaybeMissing::Missing,
            f_maxTokens: MaybeMissing::Missing,
            f_stop: MaybeMissing::Missing,
        }
    }

    pub(crate) fn validate_selection(
        &self,
        selection: &T_ModelSelection,
    ) -> Result<(), ProviderFailure> {
        let id =
            String::from_utf16(&selection.f_model.0).map_err(|_| invalid("Invalid model id"))?;
        if !self.models.contains_key(&id) {
            return Err(invalid(
                "The selected model is not in the configured catalog",
            ));
        }
        self.resolve(Self::call_config(selection)).map(|_| ())
    }

    pub fn owner_model_catalog(&self) -> Option<serde_json::Value> {
        use serde_json::json;
        let default = self
            .default_model
            .read(|selection| serde_json::to_value(selection))?
            .ok()?;
        let efforts = [
            (
                Effort::Off,
                "Off",
                "Use for simple tasks that do not need reasoning.",
            ),
            (
                Effort::Low,
                "Low",
                "Prefer for routine or latency-sensitive tasks.",
            ),
            (Effort::High, "High", "The default balance for most tasks."),
            (
                Effort::Max,
                "Max",
                "Reserve for the hardest quality-first tasks.",
            ),
        ];
        let reasoning = json!({
            "efforts": efforts.iter().filter(|(effort, _, _)| !self.thinking_disabled || *effort == Effort::Off)
                .map(|(effort, name, description)| json!({"id":effort.name(),"name":name,"description":description}))
                .collect::<Vec<_>>(),
            "defaultEffort": self.default_effort.name(),
        });
        let models = self
            .models
            .iter()
            .map(|(id, model)| {
                let mut entry = json!({"id":id,"name":model.name,"reasoning":reasoning});
                if let Some(description) = &model.description {
                    entry["description"] = json!(description);
                }
                entry
            })
            .collect::<Vec<_>>();
        let groups = if models.is_empty() {
            Vec::new()
        } else {
            vec![json!({"id":self.route_id(),"name":"DeepSeek","models":models})]
        };
        let routable = if groups.is_empty() {
            Vec::new()
        } else {
            vec![self.route_id()]
        };
        Some(json!({"default":default,"routableProviders":routable,"groups":groups,"failures":[]}))
    }

    pub fn route_id(&self) -> &'static str {
        http_contract::API_KEY_PROVIDER
    }

    pub fn resolve(
        &self,
        mut config: T_LlmCallConfig,
    ) -> Result<ResolvedApiKeyCall<'_>, ProviderFailure> {
        if !config
            .f_provider
            .0
            .iter()
            .copied()
            .eq(self.route_id().encode_utf16())
        {
            return Err(ProviderFailure::new(
                "NO_ADAPTER",
                "Configured model route is not the DeepSeek API-key provider",
            ));
        }
        let model = String::from_utf16(&config.f_model.0)
            .map_err(|_| invalid("Invalid DeepSeek model id"))?;
        if model.is_empty() {
            return Err(invalid("Missing DeepSeek model id"));
        }
        let info = self.models.get(&model);
        let effort_defaulted = config.f_reasoningEffort.is_missing();
        let limit_defaulted = config.f_maxTokens.is_missing();
        if effort_defaulted {
            config.f_reasoningEffort =
                MaybeMissing::Present(WireText::from(self.default_effort.name()).into());
        } else if let MaybeMissing::Present(effort) = &config.f_reasoningEffort {
            let requested = String::from_utf16_lossy(&effort.value().0);
            if !matches!(requested.as_str(), "off" | "low" | "high" | "max")
                || self.thinking_disabled && requested != "off"
            {
                return Err(ProviderFailure::new(
                    "UNSUPPORTED_REASONING_EFFORT",
                    format!("DeepSeek Messages does not support reasoning effort {requested}"),
                ));
            }
        }
        if limit_defaulted {
            let max_tokens = info
                .and_then(|info| info.max_tokens)
                .unwrap_or(self.default_max_tokens);
            config.f_maxTokens =
                MaybeMissing::Present(WireNumber::from_finite(max_tokens as f64).unwrap());
        } else if let MaybeMissing::Present(limit) = config.f_maxTokens {
            positive(limit.get(), "maxTokens")?;
        }
        let context = info.map_or(self.default_context_window, |info| info.context_window);
        let defaults = T_LlmCallConfigAdapterDefaults {
            f_reasoningEffort: if effort_defaulted {
                MaybeMissing::Present(crate::wire::LiteralBool::<true>)
            } else {
                MaybeMissing::Missing
            },
            f_maxTokens: if limit_defaulted {
                MaybeMissing::Present(crate::wire::LiteralBool::<true>)
            } else {
                MaybeMissing::Missing
            },
        };
        Ok(ResolvedApiKeyCall {
            provider: self,
            config,
            defaults,
            context_window: WireNumber::from_finite(context as f64).unwrap(),
            image_policy: info.and_then(|info| info.image_policy),
            tool_update: info.map_or(ToolUpdateMode::Unsupported, |info| info.tool_update),
            route: MessagesRoute {
                default_max_tokens: self.default_max_tokens,
                model_max_tokens: info.and_then(|info| info.max_tokens),
                default_reasoning_effort: Some(self.default_effort.name()),
                thinking_disabled: self.thinking_disabled,
                system_updates_in_history: info.is_some_and(|info| info.system_updates),
            },
        })
    }

    fn credential(&self) -> Result<MessagesCredential, ProviderFailure> {
        let raw = if let Some(store) = &self.store {
            store
                .resolve_api_key(&self.reference, &self.launch)
                .map_err(|_| {
                    ProviderFailure::new(
                        "INVALID_CREDENTIAL",
                        "Cannot read private DeepSeek credentials",
                    )
                })?
        } else {
            credentials::inherited_api_key(&self.reference, &self.launch)
        }
        .ok_or_else(|| {
            ProviderFailure::new(
                "MISSING_CREDENTIAL",
                format!(
                    "No API key is available for DeepSeek credential reference {}",
                    self.reference
                ),
            )
        })?;
        let utf16: Vec<_> = raw.encode_utf16().collect();
        let trimmed = crate::js_text::trim(&utf16);
        if trimmed.is_empty() || !trimmed.iter().all(|unit| (0x21..=0x7e).contains(unit)) {
            return Err(ProviderFailure::new(
                "INVALID_CREDENTIAL",
                format!(
                    "DeepSeek credential reference {} must contain a raw API key",
                    self.reference
                ),
            ));
        }
        let header =
            HeaderValue::from_bytes(&trimmed.iter().map(|unit| *unit as u8).collect::<Vec<_>>())
                .map_err(|_| {
                    ProviderFailure::new("INVALID_CREDENTIAL", "Invalid DeepSeek credential header")
                })?;
        let mut headers = HeaderMap::new();
        headers.insert("x-api-key", header);
        MessagesCredential::new(&self.base_url, CredentialKind::ApiKey, headers, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::launch_environment::{Layer, Source};
    use serde_json::json;

    #[test]
    fn binds_exact_model_defaults_and_resolves_named_launch_key() {
        let home = tempfile::tempdir().unwrap();
        let launch = Snapshot::from_layers(
            [Layer {
                source: Source::Process,
                path: None,
                values: vec![("TEST_PROVIDER_KEY".into(), "  mock-api-key  ".into())],
            }],
            false,
        );
        let provider = DeepSeekApiKeyProvider::mount(
            &json!({"baseURL":"https://example.invalid/anthropic","apiKeyEnv":"TEST_PROVIDER_KEY",
                "maxTokens":100,"defaultContextWindow":1000,"reasoningEffort":"low",
                "models":[{"id":"vision","maxTokens":50,"contextWindow":500,
                    "inputModalities":["text","image"],"systemPromptUpdate":"in-history","toolUpdate":"addition-only"}]
            }),
            None, None, home.path(), launch,
        ).unwrap();
        let config =
            serde_json::from_value(json!({"provider":"deepseek-official","model":"vision"}))
                .unwrap();
        let resolved = provider.resolve(config).unwrap();
        let step = resolved.step_request(&[], false);
        assert!(resolved.accepts_images());
        assert!(resolved.credential().is_ok());
        assert_eq!(step.context_window.unwrap().get(), 500.0);
        assert!(step.tool_update == ToolUpdateMode::AdditionOnly);
        assert!(step.system_updates_in_history);
        assert_eq!(
            serde_json::to_value(step.config).unwrap()["maxTokens"],
            50.0
        );
        assert_eq!(
            serde_json::to_value(step.defaults).unwrap(),
            json!({"maxTokens":true,"reasoningEffort":true})
        );
        let custom = serde_json::from_value(
            json!({"provider":"deepseek-official","model":"unknown","reasoningEffort":"max"}),
        )
        .unwrap();
        let custom = provider.resolve(custom).unwrap();
        assert!(!custom.accepts_images());
        assert_eq!(
            custom
                .step_request(&[], false)
                .context_window
                .unwrap()
                .get(),
            1000.0
        );
    }
}
