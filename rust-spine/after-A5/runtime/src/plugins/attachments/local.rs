//! `@deepseek-ai/dsh-attachment-local`: `LocalAttachmentStore` under
//! `<dshHome>/attachments/v1`, request-image cache under
//! `dshCachePath({ dshHome }, 'attachments')`, over `crate::attachment_store`.
use super::{AttachmentRef, AttachmentStore, AttachmentsService, FileRef, ImageInput, ImageLimits, ImageRequestTarget, RequestResult, Result, StoredImage};
use crate::atomic_write::AbortSignal;
use crate::attachment_store::LocalAttachments;
use crate::plugin_host::{BoxFuture, Context, Inject, Plugin, ServiceBridge};
use crate::raster::{request::ResizePolicy, Settings};
use crate::wire::{WireNumber, WireText};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::sync::Arc;

pub const PACKAGE: &str = "@deepseek-ai/dsh-attachment-local";

/// The resolved `LocalAttachmentStore.Config`.
pub struct LocalConfig {
    pub dsh_home: Option<String>,
    pub settings: Settings,
    pub concurrency: usize,
    pub request: ResizePolicy,
}

impl LocalConfig {
    /// `LocalAttachmentStore.Config(config)` (Schemastery), then the
    /// constructor's own range checks.
    pub fn parse(config: &Value) -> std::result::Result<Self, String> {
        let input = (!config.is_null()).then_some(config);
        let resolved = crate::plugin_config::resolve(
            "packages/attachment/attachment-local/src/index.ts",
            "LocalAttachmentStore.Config",
            input,
        )?
        .unwrap_or_else(|| Value::Object(Default::default()));
        let number = |name: &str| -> std::result::Result<f64, String> {
            resolved[name].as_f64().ok_or_else(|| format!("attachment-local: invalid {name}"))
        };
        let wire = |name: &str| -> std::result::Result<WireNumber, String> {
            WireNumber::from_finite(number(name)?).ok_or_else(|| format!("attachment-local: invalid {name}"))
        };
        let mut settings = Settings::default();
        let limits = &mut settings.limits;
        limits.f_maxImageBytes = wire("maxImageBytes")?;
        limits.f_maxImagesPerMessage = wire("maxImagesPerMessage")?;
        limits.f_maxMessageImageBytes = wire("maxMessageImageBytes")?;
        limits.f_maxImagePixels = wire("maxImagePixels")?;
        limits.f_maxImageDimension = wire("maxImageDimension")?;
        settings.policy.max_pixels = number("normalizedImageMaxPixels")?;
        settings.policy.max_dimension = number("normalizedImageMaxDimension")?;
        settings.policy.max_bytes = number("normalizedImageMaxBytes")?;
        let min_shrink_factor = number("requestImageMinShrinkFactor")?;
        let byte_headroom = number("requestImageByteHeadroom")?;
        if !min_shrink_factor.is_finite() || min_shrink_factor <= 1.0 {
            return Err("attachment-local: requestImageMinShrinkFactor must be a finite number greater than one".into());
        }
        if !byte_headroom.is_finite() || byte_headroom <= 0.0 || byte_headroom > 1.0 {
            return Err("attachment-local: requestImageByteHeadroom must be a finite number in (0, 1]".into());
        }
        let concurrency = number("imageCompressionConcurrency")?;
        if concurrency.fract() != 0.0 || !(1.0..=crate::raster::MAX_CONCURRENCY as f64).contains(&concurrency) {
            return Err(format!(
                "attachment-local: imageCompressionConcurrency must be an integer from 1 through {}",
                crate::raster::MAX_CONCURRENCY
            ));
        }
        let request = ResizePolicy {
            min_shrink_factor,
            byte_headroom,
        };
        Ok(Self {
            dsh_home: resolved.get("dshHome").and_then(Value::as_str).map(str::to_owned),
            settings,
            concurrency: concurrency as usize,
            request,
        })
    }
}

/// `LocalAttachmentStore`.
pub struct LocalAttachmentStore {
    pub store: LocalAttachments,
}

impl LocalAttachmentStore {
    /// `new LocalAttachmentStore(ctx, config)` for a resolved home.
    pub fn new(dsh_home: &Path, config: LocalConfig) -> std::result::Result<Self, String> {
        let store = LocalAttachments::with_request_settings(
            dsh_home.join("attachments").join("v1"),
            dsh_home.join("cache").join("attachments"),
            config.settings,
            config.concurrency,
            config.request,
        )
        .map_err(|error| error.to_string())?;
        Ok(Self { store })
    }

    /// `this.root`.
    pub fn root(&self) -> &Path {
        self.store.root()
    }
}

impl AttachmentStore for LocalAttachmentStore {
    fn image_limits(&self) -> &ImageLimits {
        self.store.image_limits()
    }
    fn validate_image(&self, input: ImageInput) -> BoxFuture<'_, Result<()>> {
        Box::pin(self.store.validate_image(input))
    }
    fn save_image(&self, input: ImageInput) -> BoxFuture<'_, Result<AttachmentRef>> {
        Box::pin(self.store.save_image_input(input))
    }
    /// The override: prepare every member (bounded by the compression
    /// limiter), then commit in order.
    fn save_images(&self, inputs: Vec<ImageInput>) -> BoxFuture<'_, Result<Vec<AttachmentRef>>> {
        Box::pin(async move { crate::attachment_store::ImageBatchAdmission::save_images(&self.store, inputs).await })
    }
    fn read_image(&self, reference: AttachmentRef, signal: Option<AbortSignal>) -> BoxFuture<'_, Result<StoredImage>> {
        Box::pin(async move {
            let prepared = self.store.read_stored_image(reference, signal.as_ref()).await?;
            Ok(StoredImage {
                data: prepared.data,
                reference: prepared.reference,
            })
        })
    }
    fn image_host_path(&self, reference: &AttachmentRef) -> Result<Option<PathBuf>> {
        let id = String::from_utf16_lossy(&reference.f_attachmentId.value().0);
        let (path, _) = crate::image_store::normalized_object_path(self.store.root(), &id).map_err(|e| {
            crate::error_classes::port_error_713e480fd4f9::AttachmentError(
                &WireText::from(e.message),
                &WireText::from(e.code.as_str()),
                None,
            )
        })?;
        Ok(Some(path))
    }
    fn save_file(&self, data: Vec<u8>, name: Option<WireText>) -> BoxFuture<'_, Result<FileRef>> {
        Box::pin(async move { self.store.save_file(&data, name.as_ref()).await })
    }
    fn file_host_path(&self, reference: &FileRef) -> Result<Option<PathBuf>> {
        self.store.stored_file_path(reference).map(Some)
    }
    fn read_image_request(
        &self,
        reference: AttachmentRef,
        target: ImageRequestTarget,
        signal: Option<AbortSignal>,
    ) -> BoxFuture<'_, RequestResult> {
        Box::pin(async move { self.store.read_image_request(reference, target, signal.as_ref()).await })
    }
}

struct Opaque;
impl ServiceBridge for Opaque {}

struct LocalPlugin;

impl Plugin for LocalPlugin {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&[])
    }
    fn apply(&self, ctx: &Context, config: Value) -> std::result::Result<(), String> {
        let config = LocalConfig::parse(&config)?;
        // `resolveDshHome(config.dshHome)`: the configured home, else
        // `$DSH_HOME`, else `~/.dsh`.
        let facts = ctx.facts();
        let env_home = facts.env.get("DSH_HOME").map(PathBuf::from);
        let home = crate::home_paths::resolve_home(
            &facts.home,
            config.dsh_home.as_deref().map(Path::new),
            env_home.as_deref(),
        )?;
        let store = LocalAttachmentStore::new(&home, config)?;
        ctx.provide("attachments", Arc::new(AttachmentsService(Arc::new(store))), Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == PACKAGE).then(|| Arc::new(LocalPlugin) as Arc<dyn Plugin>)
}
