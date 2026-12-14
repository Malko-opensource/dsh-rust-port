use crate::errno_predicates::port_store_98ead2638c19::io_at_18272 as image_is_missing;
use super::{cancelled, ImageBatchAdmission, ImageInput, LocalAttachments, Result, StoreFailure};
use crate::{
    atomic_write::AbortSignal,
    digest::hex_sha256,
    error_classes::NativeCause,
    raster::{self, Prepared, Settings},
    read_image::{AttachmentRef, AttachmentStore, Limits, MediaType, SaveError},
    wire::{MaybeMissing, WireText},
};
use std::{io, sync::Arc};
use tokio::sync::mpsc::unbounded_channel;

use super::compression::{self, CompressionLimiter, Slot, Start};
pub(super) type Job = Box<dyn FnOnce(&Settings, Slot) + Send>;
pub(super) struct ImageWorkers {
    pub settings: Arc<Settings>,
    limiter: Arc<CompressionLimiter>,
}
impl ImageWorkers {
    pub(super) fn new(settings: Settings, limit: usize) -> io::Result<Self> {
        if !(1..=raster::MAX_CONCURRENCY).contains(&limit) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput,
            format!("attachment-local: imageCompressionConcurrency must be an integer from 1 through {}",raster::MAX_CONCURRENCY)));
        }
        Ok(Self {
            settings: Arc::new(settings),
            limiter: Arc::new(CompressionLimiter::new(limit)),
        })
    }
    // Enqueue the entire batch in input order before releasing the lock. Jobs that were
    // already accepted continue even after the caller has observed a failed sibling.
    async fn prepare(self: &Arc<Self>, inputs: Vec<ImageInput>) -> Result<Vec<Prepared>> {
        let count = inputs.len();
        let (done, mut results) = unbounded_channel();
        let jobs = inputs.into_iter().enumerate().map(|(index, input)| {
            let done = done.clone();
            Box::new(move |settings: &Settings, slot: Slot| {
                let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    raster::prepare(input, settings)
                }))
                .unwrap_or_else(|_| Err(io::Error::other("Image worker panicked").into()));
                drop(slot);
                let _ = done.send((index, result.map_err(compression::normalize)));
            }) as Job
        });
        self.enqueue(jobs);
        drop(done);
        let mut ordered: Vec<Option<Prepared>> = (0..count).map(|_| None).collect();
        for _ in 0..count {
            let (i, result) = results
                .recv()
                .await
                .ok_or_else(|| io::Error::other("Image worker disconnected"))?;
            ordered[i] = Some(result?);
        }
        Ok(ordered
            .into_iter()
            .map(|item| item.expect("each image completes exactly once"))
            .collect())
    }
    pub(super) fn enqueue(&self, jobs: impl IntoIterator<Item = Job>) {
        self.limiter.submit(jobs.into_iter().map(|job| {
            let settings = self.settings.clone();
            Box::new(move |slot| {
                tokio::task::spawn_blocking(move || job(&settings, slot));
            }) as Start
        }));
    }
}
impl LocalAttachments {
    pub fn with_image_settings(
        root: std::path::PathBuf,
        settings: Settings,
        concurrency: usize,
    ) -> io::Result<Self> {
        let home = if root.ends_with(std::path::Path::new("attachments").join("v1")) {
            root.parent()
                .and_then(std::path::Path::parent)
                .unwrap_or(&root)
        } else {
            &root
        };
        let cache = home.join("cache").join("attachments");
        Self::with_request_settings(root, cache, settings, concurrency, Default::default())
    }
    pub async fn validate_image(&self, input: ImageInput) -> Result<()> {
        self.images.prepare(vec![input]).await.map(drop)
    }
    pub(crate) fn image_limits(&self) -> &crate::read_image::Limits {
        &self.images.settings.limits
    }

    pub async fn save_image_input(&self, input: ImageInput) -> Result<AttachmentRef> {
        let p = self
            .images
            .prepare(vec![input])
            .await?
            .pop()
            .expect("single input");
        self.commit_prepared_image(&p.data, p.reference).await
    }
    pub async fn read_stored_image(
        &self,
        reference: AttachmentRef,
        signal: Option<&AbortSignal>,
    ) -> Result<Prepared> {
        cancelled(signal)?;
        let store = self.clone();
        let signal = signal.cloned();
        tokio::task::spawn_blocking(move || store.read_stored_blocking(reference, signal.as_ref()))
            .await
            .map_err(io::Error::other)?
    }
    pub(super) fn read_stored_blocking(
        &self,
        reference: AttachmentRef,
        signal: Option<&AbortSignal>,
    ) -> Result<Prepared> {
        cancelled(signal)?;
        let id = String::from_utf16_lossy(&reference.f_attachmentId.value().0);
        let (path, hash) = crate::image_store::normalized_object_path(&self.root, &id)
            .map_err(|e| raster::failure((e.code.as_str(), e.message), None))?;
        let data = match read_image_bytes(&path, signal) {
            Ok(data) => data,
            Err(e) => {
                cancelled(signal)?;
                if image_is_missing(&e) {
                    return Err(raster::failure(
                        ("ATTACHMENT_NOT_FOUND", "Attachment object is missing."),
                        None,
                    ));
                }
                return Err(raster::failure(
                    ("ATTACHMENT_READ_FAILED", "Unable to read image attachment."),
                    Some(NativeCause::from_error(e)),
                ));
            }
        };
        cancelled(signal)?;
        if hex_sha256(&data) != hash {
            return Err(raster::failure(
                (
                    "ATTACHMENT_CORRUPT",
                    "Stored attachment failed integrity verification.",
                ),
                None,
            ));
        }
        let facts = raster::probe_image(&data)?;
        cancelled(signal)?;
        if facts.media_type != reference.f_mediaType
            || reference.f_bytes.get() != data.len() as f64
            || facts.width as f64 != reference.f_width.get()
            || facts.height as f64 != reference.f_height.get()
        {
            return Err(raster::failure(
                (
                    "ATTACHMENT_CORRUPT",
                    "Stored attachment metadata does not match its reference.",
                ),
                None,
            ));
        }
        Ok(Prepared { data, reference })
    }
}
impl ImageBatchAdmission for LocalAttachments {
    async fn save_images(&self, inputs: Vec<ImageInput>) -> Result<Vec<AttachmentRef>> {
        raster::validate_batch(&inputs, &self.images.settings.limits)?;
        let prepared = self.images.prepare(inputs).await?;
        let mut refs = Vec::with_capacity(prepared.len());
        for p in prepared {
            refs.push(self.commit_prepared_image(&p.data, p.reference).await?);
        }
        Ok(refs)
    }
}
impl AttachmentStore for LocalAttachments {
    type Error = StoreFailure;
    fn limits(&self) -> &Limits {
        &self.images.settings.limits
    }
    async fn save_image(
        &self,
        data: Vec<u8>,
        media: MediaType,
        name: WireText,
    ) -> std::result::Result<AttachmentRef, SaveError<Self::Error>> {
        self.save_image_input(ImageInput {
            data,
            media_type: media,
            name: MaybeMissing::Present(name),
        })
        .await
        .map_err(|e| match e {
            StoreFailure::Attachment(e) => SaveError::Native(e),
            other => SaveError::Other(other),
        })
    }
}

// Node checks the AbortSignal between reads of a regular file. The caller
// maps an interrupted read back to the exact signal reason.
pub(crate) fn read_image_bytes(
    path: &std::path::Path,
    signal: Option<&AbortSignal>,
) -> io::Result<Vec<u8>> {
    let Some(signal) = signal else {
        return std::fs::read(path);
    };
    use std::io::Read;
    let check = || {
        if signal.reason().is_some() {
            Err(io::Error::new(
                io::ErrorKind::Interrupted,
                "Image read aborted",
            ))
        } else {
            Ok(())
        }
    };
    check()?;
    let mut file = std::fs::File::open(path)?;
    let mut data = Vec::new();
    let mut chunk = vec![0u8; 512 * 1024];
    loop {
        check()?;
        match file.read(&mut chunk) {
            Ok(0) => return Ok(data),
            Ok(size) => data.extend_from_slice(&chunk[..size]),
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
}
