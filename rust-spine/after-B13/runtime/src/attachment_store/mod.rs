//! Versioned content-addressed local storage shared by file uploads and normalized images.
mod admission;
mod compression;
mod contract;
pub use compression::{compression_failure, CompressionError, CompressionLimiter};
mod files;
mod images;
pub(crate) use images::read_image_bytes;
mod request;
pub use request::{RequestCancelled, RequestResult};
mod publish;
use crate::digest::hex_sha256 as digest;
pub use crate::wire_records::port_types_ab8501ad3776::{
    T_EncodedFileAttachment as EncodedFile, T_EncodedImageAttachment as EncodedImage,
    T_FileAttachmentRef as FileRef,
};
use crate::{
    atomic_write::{AbortReason, AbortSignal},
    error_classes::{NativeCause, NativeError},
    read_image::AttachmentRef,
    wire::WireText,
};
pub use admission::{
    admit_encoded_file, admit_encoded_images, FileAdmission, ImageBatchAdmission, ImageInput,
};
pub use files::{file_leaf_name, FileReadStream};
pub use publish::{
    publish_immutable_alias, publish_immutable_object, publish_immutable_object_stream, Chunks,
    Published,
};
use std::{
    io,
    path::{Path, PathBuf},
};

#[derive(Debug)]
pub enum StoreFailure {
    Attachment(NativeError),
    Io(io::Error),
    Aborted(AbortReason),
    Rejected(NativeCause),
}
pub type Result<T> = std::result::Result<T, StoreFailure>;
impl From<NativeError> for StoreFailure {
    fn from(e: NativeError) -> Self {
        Self::Attachment(e)
    }
}
impl From<io::Error> for StoreFailure {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl StoreFailure {
    fn write_failed(self) -> Self {
        let cause = match self {
            Self::Attachment(e)
                if e.is_instance_of(
                    "packages/attachment/attachment/src/error.ts",
                    "AttachmentError",
                ) =>
            {
                return Self::Attachment(e)
            }
            Self::Attachment(e) => NativeCause::from_error(e),
            Self::Io(e) => NativeCause::from_error(e),
            Self::Rejected(c) => c,
            Self::Aborted(r) => NativeCause::new(r),
        };
        contract::write_failed(cause).into()
    }
}
pub(crate) fn cancelled(signal: Option<&AbortSignal>) -> Result<()> {
    match signal.and_then(AbortSignal::reason) {
        Some(reason) => Err(StoreFailure::Aborted(reason)),
        None => Ok(()),
    }
}
#[derive(Clone)]
pub struct LocalAttachments {
    root: PathBuf,
    images: std::sync::Arc<images::ImageWorkers>,
    requests: std::sync::Arc<request::Requests>,
}
impl LocalAttachments {
    pub fn new(root: PathBuf) -> Self {
        Self::with_image_settings(
            root,
            crate::raster::Settings::default(),
            crate::raster::DEFAULT_CONCURRENCY,
        )
        .expect("source default compression concurrency")
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn read_history_image(
        &self,
        reference: &crate::image_store::ImageReference,
    ) -> std::result::Result<Vec<u8>, crate::image_store::AttachmentError> {
        crate::image_store::read_image(&self.root, reference)
    }
    pub async fn commit_prepared_image(
        &self,
        data: &[u8],
        reference: AttachmentRef,
    ) -> Result<AttachmentRef> {
        let id = String::from_utf16_lossy(&reference.f_attachmentId.value().0);
        let (target, hash) =
            crate::image_store::normalized_object_path(&self.root, &id).map_err(|e| {
                crate::error_classes::port_error_713e480fd4f9::AttachmentError(
                    &WireText::from(e.message),
                    &WireText::from(e.code.as_str()),
                    None,
                )
            })?;
        if digest(data) != hash || data.len() as f64 != reference.f_bytes.get() {
            return Err(contract::invalid_prepared().into());
        }
        publish_immutable_object(&self.root, &target, data, hash).await?;
        Ok(reference)
    }
}
