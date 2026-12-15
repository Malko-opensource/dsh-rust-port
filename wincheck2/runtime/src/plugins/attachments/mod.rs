//! `@deepseek-ai/dsh-attachment`: the durable attachment storage seam
//! (`ctx.attachments`, the abstract `AttachmentStore`), and
//! `@deepseek-ai/dsh-attachment-local` ([`local`]), its host-filesystem
//! provider over the ported content-addressed store in
//! `crate::attachment_store`.
//!
//! The service is provided as [`AttachmentsService`] under `attachments`.
//! Methods with a default body keep the abstract class's default rejection
//! or answer, so a provider without verbatim files or request projection
//! behaves as the original's.
//!
//! Not on this object-safe seam yet (known difference, consumers bind
//! `LocalAttachments` directly): the streamed file methods
//! (`saveFileStream`, `readFileStream`), whose chunk sources are async
//! traits in the ported store, and `admitPromptContent`, which the host's
//! prompt admission performs through `LocalAttachments::admit_prompt_images`.
pub mod local;

pub use crate::attachment_store::{
    EncodedFile, EncodedImage, FileRef, ImageInput, RequestResult, StoreFailure,
};
pub use crate::raster::request::Target as ImageRequestTarget;
pub use crate::read_image::{AttachmentRef, Limits as ImageLimits};

use crate::atomic_write::AbortSignal;
use crate::error_classes::port_error_713e480fd4f9::AttachmentError;
use crate::plugin_host::{BoxFuture, Context};
use crate::wire::{MaybeMissing, WireText};
use std::path::PathBuf;
use std::sync::Arc;

pub type Result<T> = std::result::Result<T, StoreFailure>;

/// `StoredImageAttachment`: verified bytes and the normalized reference.
pub struct StoredImage {
    pub data: Vec<u8>,
    pub reference: AttachmentRef,
}

fn attachment_error(message: &str, code: &str) -> StoreFailure {
    AttachmentError(&WireText::from(message), &WireText::from(code), None).into()
}

/// `AttachmentStore` (abstract class of dsh-attachment).
pub trait AttachmentStore: Send + Sync {
    /// `imageLimits`.
    fn image_limits(&self) -> &ImageLimits;

    /// `validateImage(input)`: decode fully without persisting.
    fn validate_image(&self, input: ImageInput) -> BoxFuture<'_, Result<()>>;

    /// `saveImage(input)`.
    fn save_image(&self, input: ImageInput) -> BoxFuture<'_, Result<AttachmentRef>>;

    /// `saveImages(inputs)`: `validateImageBatch`, `validateImage` on every
    /// member, then `saveImage` in order.
    fn save_images(&self, inputs: Vec<ImageInput>) -> BoxFuture<'_, Result<Vec<AttachmentRef>>> {
        Box::pin(async move {
            crate::raster::validate_batch(&inputs, self.image_limits())?;
            for input in &inputs {
                self.validate_image(copy_input(input)).await?;
            }
            let mut refs = Vec::with_capacity(inputs.len());
            for input in inputs {
                refs.push(self.save_image(input).await?);
            }
            Ok(refs)
        })
    }

    /// `readImage(ref, signal)`.
    fn read_image(&self, reference: AttachmentRef, signal: Option<AbortSignal>) -> BoxFuture<'_, Result<StoredImage>>;

    /// `imageHostPath(ref)`: `None` unless the backend is host-file-backed.
    fn image_host_path(&self, _reference: &AttachmentRef) -> Result<Option<PathBuf>> {
        Ok(None)
    }

    /// `saveFile(input)`.
    fn save_file(&self, _data: Vec<u8>, _name: Option<WireText>) -> BoxFuture<'_, Result<FileRef>> {
        Box::pin(async {
            Err(attachment_error(
                "The mounted attachment provider cannot store verbatim files.",
                "ATTACHMENT_FILES_UNSUPPORTED",
            ))
        })
    }

    /// `fileHostPath(ref)`.
    fn file_host_path(&self, _reference: &FileRef) -> Result<Option<PathBuf>> {
        Ok(None)
    }

    /// `readImageRequest(ref, target, signal)`.
    fn read_image_request(
        &self,
        _reference: AttachmentRef,
        _target: ImageRequestTarget,
        signal: Option<AbortSignal>,
    ) -> BoxFuture<'_, RequestResult> {
        Box::pin(async move {
            crate::attachment_store::cancelled(signal.as_ref()).map_err(Arc::new)?;
            Err(Arc::new(attachment_error(
                "The mounted attachment provider cannot derive model-request images.",
                "ATTACHMENT_PROJECTION_UNSUPPORTED",
            )))
        })
    }

    /// `admitEncodedFile(input)`: decode canonical base64, then `saveFile`.
    fn admit_encoded_file(&self, file: EncodedFile) -> BoxFuture<'_, Result<FileRef>> {
        Box::pin(async move { crate::attachment_store::admit_encoded_file(&Dyn(self), file).await })
    }

    /// `isAttachmentError(error)`.
    fn is_attachment_error(&self, error: Option<&crate::error_classes::NativeError>) -> bool {
        crate::read_image::is_attachment_error(error)
    }
}

struct Dyn<'a, S: ?Sized>(&'a S);

impl<S: AttachmentStore + ?Sized> crate::attachment_store::FileAdmission for Dyn<'_, S> {
    async fn save_file_bytes(&self, data: Vec<u8>, name: Option<&WireText>) -> Result<FileRef> {
        self.0.save_file(data, name.map(|n| WireText(n.0.clone()))).await
    }
}

fn copy_input(input: &ImageInput) -> ImageInput {
    ImageInput {
        data: input.data.clone(),
        media_type: input.media_type,
        name: match &input.name {
            MaybeMissing::Missing => MaybeMissing::Missing,
            MaybeMissing::Present(name) => MaybeMissing::Present(WireText(name.0.clone())),
        },
    }
}

/// The `attachments` service value.
pub struct AttachmentsService(pub Arc<dyn AttachmentStore>);

/// `ctx.attachments`, when a provider is mounted.
pub fn attachments(ctx: &Context) -> Option<Arc<dyn AttachmentStore>> {
    ctx.get::<AttachmentsService>("attachments").map(|service| service.0.clone())
}

/// `admitEncodedImages(attachments, images)` over the service seam:
/// canonical base64 on every member, then `saveImages` (batch limits,
/// per-image validation, ordered commit).
pub async fn admit_encoded_images(
    store: &dyn AttachmentStore,
    images: Vec<EncodedImage>,
) -> Result<Vec<AttachmentRef>> {
    struct Batch<'a>(&'a dyn AttachmentStore);
    impl crate::attachment_store::ImageBatchAdmission for Batch<'_> {
        async fn save_images(&self, inputs: Vec<ImageInput>) -> Result<Vec<AttachmentRef>> {
            self.0.save_images(inputs).await
        }
    }
    crate::attachment_store::admit_encoded_images(&Batch(store), images).await
}

/// An `AttachmentError` thrown by the store, if this failure is one
/// (`error instanceof AttachmentError`).
pub fn attachment_error_of(failure: &StoreFailure) -> Option<&crate::error_classes::NativeError> {
    match failure {
        StoreFailure::Attachment(error)
            if error.is_instance_of("packages/attachment/attachment/src/error.ts", "AttachmentError") =>
        {
            Some(error)
        }
        _ => None,
    }
}

/// The message a failed store call rejects with.
pub fn failure_message(failure: &StoreFailure) -> String {
    match failure {
        StoreFailure::Attachment(error) => error.message_string(),
        StoreFailure::Io(error) => error.to_string(),
        StoreFailure::Aborted(reason) => reason.message.clone(),
        StoreFailure::Rejected(cause) => cause
            .downcast_ref::<crate::error_classes::NativeError>()
            .map_or_else(|| "attachment store rejected the image".to_owned(), |error| error.message_string()),
    }
}

/// The plugins of this package family.
pub fn plugin(name: &str) -> Option<Arc<dyn crate::plugin_host::Plugin>> {
    local::plugin(name)
}

#[cfg(test)]
mod tests;
