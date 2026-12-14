//! `read_image` of dsh-tool-fs (read-image.ts). `src/index.ts` registers it
//! inside `ctx.inject(['attachments'], …)`: [`mount`] adds a child fiber that
//! injects `attachments`, so the tool exists only while an attachment store
//! is mounted. The tool body is the shared port in `crate::read_image`
//! (`ImageReadTool::execute`), driven through an [`ImageHost`] over this
//! plugin's `fs` service, `ctx.attachments` and the invocation.
//!
//! Interim seams (host gaps, recorded known differences):
//! - `llm.resolveModelInfo(...).inputModalities` (spine ask D): the port's
//!   `ModelInfo` has no input modalities, so [`input_modalities`] reports
//!   none and the route check refuses, as the original does for a model that
//!   declares no image input.
//! - `agent.options.provider/model`: not exposed by `AgentHandle`; only the
//!   Session's request header (`session.requestHeader()?.config`) routes.
//! - The output schema, `presentCall` card and concurrency declaration have
//!   no slot in the port's `ToolDefinition` (spine presentation asks).
use super::schema::{checked_arguments, ToolFailure};
use super::service::{observed, FsError, FsObservation, FsService, FsTarget};
use super::tool_fs::{actor, blocking, ensure_cwd, register};
use crate::fs_observation::{Binding, Observation};
use crate::patch_tool::{Call, HostError, Info, Target};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::attachments::{attachments, AttachmentStore as DynStore, ImageInput, StoreFailure};
use crate::read_image::{
    AttachmentRef, Failure, ImageHost, ImageReadTool, Limits, MediaType, ModelRegistry, Route, SaveError,
};
use crate::read_tool::{ExecutionDirectory, ReadTargetHost, ResolveOptions};
use crate::wire::{MaybeMissing, WireText};
use crate::wire_json::WireJson;
use serde_json::{json, Value};
use std::sync::Arc;

fn wire(text: &str) -> WireText {
    WireText(text.encode_utf16().collect())
}

fn text(value: &WireText) -> String {
    String::from_utf16_lossy(&value.0)
}

fn host_error(error: FsError) -> HostError<ToolFailure> {
    HostError::Other(error.into())
}

fn to_target(target: &FsTarget) -> Target {
    serde_json::from_value(json!({"targetKey": target.target_key, "displayPath": target.display_path}))
        .expect("FsTarget wire record")
}

fn from_target(target: &Target) -> FsTarget {
    FsTarget {
        target_key: text(target.f_targetKey.value()),
        display_path: text(&target.f_displayPath),
    }
}

/// `exec.agent?.session.requestHeader()?.config`: the newest committed
/// `request/header` event's `{ provider, model }`.
fn request_route(agent: &AgentRef) -> (Option<WireText>, Option<WireText>) {
    let header = agent
        .snapshot_events(0, None)
        .into_iter()
        .rev()
        .find(|event| event["type"] == "request/header")
        .map(|event| event["data"]["header"]["config"].clone())
        .unwrap_or(Value::Null);
    let field = |name: &str| header[name].as_str().map(wire);
    (field("provider"), field("model"))
}

/// `llm.resolveModelInfo(provider, model).inputModalities` — interim: the
/// port's `llm` reports no modalities until spine ask D.
fn input_modalities(_ctx: &Context, _provider: &str, _model: &str) -> Option<Vec<String>> {
    #[cfg(test)]
    if let Some(modalities) = tests_support::MODALITIES.lock().unwrap().get(_model) {
        return Some(modalities.clone());
    }
    None
}

#[cfg(test)]
pub(super) mod tests_support {
    /// Tests stand in for spine ask D: declared modalities by model id.
    pub static MODALITIES: std::sync::LazyLock<std::sync::Mutex<std::collections::HashMap<String, Vec<String>>>> =
        std::sync::LazyLock::new(Default::default);
}

/// `ctx.attachments` as the shared tool body's store.
struct Store(Arc<dyn DynStore>);

fn store_failure(failure: StoreFailure) -> ToolFailure {
    match failure {
        StoreFailure::Attachment(error) => native_failure(&error),
        StoreFailure::Io(error) => ToolFailure::plain(error.to_string()),
        StoreFailure::Aborted(reason) => ToolFailure::plain(reason.message),
        StoreFailure::Rejected(cause) => ToolFailure::plain(
            cause
                .downcast_ref::<crate::error_classes::NativeError>()
                .map_or_else(|| "attachment store rejected the image".to_owned(), |e| e.message_string()),
        ),
    }
}

impl crate::read_image::AttachmentStore for Store {
    type Error = ToolFailure;
    fn limits(&self) -> &Limits {
        self.0.image_limits()
    }
    async fn save_image(&self, data: Vec<u8>, media: MediaType, name: WireText) -> Result<AttachmentRef, SaveError<ToolFailure>> {
        self.0
            .save_image(ImageInput {
                data,
                media_type: media,
                name: MaybeMissing::Present(name),
            })
            .await
            .map_err(|failure| match failure {
                StoreFailure::Attachment(error) => SaveError::Native(error),
                other => SaveError::Other(store_failure(other)),
            })
    }
}

/// `ctx.get('llm')`.
struct Models {
    ctx: Context,
}

impl ModelRegistry<Signal> for Models {
    type Error = ToolFailure;
    async fn resolve_input_modalities(
        &self,
        provider: &WireText,
        model: &WireText,
        _signal: Option<&Signal>,
    ) -> Call<Option<Vec<WireText>>, ToolFailure> {
        Ok(input_modalities(&self.ctx, &text(provider), &text(model))
            .map(|modalities| modalities.iter().map(|m| wire(m)).collect()))
    }
}

/// One `read_image` execution's view of the host.
struct Host {
    ctx: Context,
    fs: Arc<FsService>,
    call: ToolInvocation,
    store: Option<Store>,
    models: Option<Models>,
    provider: Option<WireText>,
    model: Option<WireText>,
}

impl ExecutionDirectory for Host {
    type Error = ToolFailure;
    type Agent = AgentRef;
    type Signal = Signal;
    fn agent(&self) -> Option<&AgentRef> {
        Some(&self.call.agent)
    }
    fn signal(&self) -> Option<&Signal> {
        Some(&self.call.signal)
    }
    async fn ensure_directory(&self, _agent: &AgentRef, _signal: Option<&Signal>) -> Call<WireText, ToolFailure> {
        ensure_cwd(&self.ctx, &self.call).await.map(|cwd| wire(&cwd)).map_err(host_error)
    }
}

impl ReadTargetHost for Host {
    async fn resolve(&self, path: &WireText, options: ResolveOptions<'_, Signal>) -> Call<Target, ToolFailure> {
        let fs = self.fs.clone();
        let path = text(path);
        let cwd = options.cwd.as_ref().map(text);
        let signal = options.signal.cloned();
        let target = blocking(move || fs.resolve(&path, cwd.as_deref(), signal.as_ref())).await.map_err(host_error)?;
        Ok(to_target(&target))
    }
    async fn stat(&self, target: &Target, signal: Option<&Signal>) -> Call<Option<Info>, ToolFailure> {
        let fs = self.fs.clone();
        let target = from_target(target);
        let signal = signal.cloned();
        let info = blocking(move || fs.stat(&target, signal.as_ref())).await.map_err(host_error)?;
        Ok(info.map(|info| {
            let mut value = json!({"version": info.version, "type": info.file_type.as_str()});
            if let Some(size) = info.size {
                value["size"] = json!(size);
            }
            serde_json::from_value(value).expect("FsInfo wire record")
        }))
    }
    fn observation_binding(&self) -> Option<Binding<'_>> {
        None
    }
    /// `ctx.emit('fs/observed', target, observation, exec)` on this plugin's events.
    fn observed(&self, target: &Target, observation: &Observation) -> Call<(), ToolFailure> {
        let value = serde_json::to_value(observation).expect("FsObservation wire record");
        let observation = match value["version"].as_str() {
            Some(version) if value["kind"] == "present" => FsObservation::Present(version.to_owned()),
            _ => FsObservation::Absent,
        };
        observed(&self.ctx, &from_target(target), &observation, &actor(&self.call)).map_err(host_error)
    }
}

impl ImageHost for Host {
    type Store = Store;
    type Models = Models;
    fn attachments(&self) -> Option<&Store> {
        self.store.as_ref()
    }
    fn models(&self) -> Option<&Models> {
        self.models.as_ref()
    }
    fn request_route<'a>(&'a self, _agent: &'a AgentRef) -> Route<'a> {
        Route {
            provider: self.provider.as_ref(),
            model: self.model.as_ref(),
        }
    }
    fn agent_route<'a>(&'a self, _agent: &'a AgentRef) -> Route<'a> {
        Route::default()
    }
    async fn read_bytes(&self, target: &Target, signal: Option<&Signal>, cap: f64) -> Call<Vec<u8>, ToolFailure> {
        let fs = self.fs.clone();
        let target = from_target(target);
        let signal = signal.cloned();
        // `f64 as u64` saturates; the store limits are positive integers.
        blocking(move || fs.read_bytes(&target, signal.as_ref(), cap as u64)).await.map_err(host_error)
    }
    fn process_path(&self, target: &Target) -> Call<WireText, ToolFailure> {
        Ok(wire(&self.fs.process_path(&from_target(target))))
    }
}

fn native_failure(error: &crate::error_classes::NativeError) -> ToolFailure {
    let name = text(&error.name());
    let name: &'static str = match name.as_str() {
        "AttachmentError" => "AttachmentError",
        "ImageInputError" => "ImageInputError",
        "ToolContextUnavailableError" => "ToolContextUnavailableError",
        "FsError" => "FsError",
        _ => "Error",
    };
    match error.field("code") {
        Some(code) => ToolFailure::named(error.message_string(), name, text(code)),
        None => ToolFailure::plain(error.message_string()),
    }
}

fn failure(failure: Failure<ToolFailure>) -> ToolFailure {
    match failure {
        Failure::Arguments(error) => ToolFailure::named(text(&error.message), error.name, error.code),
        Failure::Host(HostError::Filesystem(issue)) => {
            ToolFailure::named(issue.error.message_string(), "FsError", issue.code.as_str())
        }
        Failure::Host(HostError::Other(failure)) => failure,
        Failure::Native(error) => native_failure(&error),
    }
}

struct ReadImage {
    ctx: Context,
    parameters: Value,
}

impl ReadImage {
    async fn run(&self, call: ToolInvocation) -> Result<ToolOutcome, ToolFailure> {
        let args = checked_arguments(&self.parameters, &call.arguments)?;
        let raw = serde_json::value::to_raw_value(&args).map_err(|e| ToolFailure::plain(e.to_string()))?;
        let doc = WireJson::from_raw(&raw).map_err(ToolFailure::plain)?;
        let fs = self.ctx.get::<FsService>("fs").ok_or_else(|| ToolFailure::plain("the fs service is unavailable"))?;
        let (provider, model) = request_route(&call.agent);
        let host = Host {
            ctx: self.ctx.clone(),
            fs,
            // Execution re-checks `ctx.get('attachments')`.
            store: attachments(&self.ctx).map(Store),
            models: self.ctx.has("llm").then(|| Models { ctx: self.ctx.clone() }),
            provider,
            model,
            call,
        };
        let value = ImageReadTool.execute(&host, &doc).await.map_err(failure)?;
        // `JSON.stringify` writes integral dimensions and byte counts without
        // a fraction (`WireNumber` serializes as `f64`).
        let content = crate::read_image::render(&value)
            .iter()
            .map(|block| super::schema::js_json(serde_json::to_value(block).expect("content block")))
            .collect();
        let meta = super::schema::js_json(
            serde_json::to_value(crate::read_image::presentation_meta(&value)).expect("path meta"),
        );
        Ok(ToolOutcome {
            content,
            is_error: false,
            meta: Some(meta),
            ..ToolOutcome::default()
        })
    }
}

struct Handler(Arc<ReadImage>);

impl ToolHandler for Handler {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = self.0.clone();
        Box::pin(async move { tool.run(call).await.unwrap_or_else(|failure| failure.outcome()) })
    }
}

/// `applyReadImageTool(ctx)`.
fn apply_read_image_tool(ctx: &Context, _config: Value) -> Result<(), String> {
    let descriptor = ImageReadTool.descriptor();
    let parameters = descriptor["parameters"].clone();
    register(
        ctx,
        ToolDefinition {
            name: "read_image".into(),
            description: descriptor["description"].as_str().unwrap_or_default().to_owned(),
            parameters: parameters.clone(),
            defer_loading: false,
        },
        Arc::new(Handler(Arc::new(ReadImage {
            ctx: ctx.clone(),
            parameters,
        }))),
    )
}

/// `ctx.inject(['attachments'], (imageCtx) => applyReadImageTool(imageCtx))`.
pub(super) fn mount(ctx: &Context) -> Result<(), String> {
    let plugin = crate::plugins::FnPlugin {
        name: "@deepseek-ai/dsh-tool-fs:read_image",
        inject: &["attachments", "tools", "fs"],
        apply: apply_read_image_tool,
    };
    ctx.plugin(Arc::new(plugin), Value::Null, crate::plugin_host::context::Scope::default())
        .map(drop)
}
