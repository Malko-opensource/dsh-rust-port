use super::{contract, EncodedFile, EncodedImage, FileRef, LocalAttachments, Result};
use crate::{
    read_image::{AttachmentRef, MediaType},
    wire::{MaybeMissing, WireText},
};
use base64::{engine::general_purpose::STANDARD, Engine};

pub struct ImageInput {
    pub data: Vec<u8>,
    pub media_type: MediaType,
    pub name: MaybeMissing<WireText>,
}
#[allow(async_fn_in_trait)]
pub trait ImageBatchAdmission {
    async fn save_images(&self, inputs: Vec<ImageInput>) -> Result<Vec<AttachmentRef>>;
}
#[allow(async_fn_in_trait)]
pub trait FileAdmission {
    async fn save_file_bytes(&self, data: Vec<u8>, name: Option<&WireText>) -> Result<FileRef>;
}
impl FileAdmission for LocalAttachments {
    async fn save_file_bytes(&self, data: Vec<u8>, name: Option<&WireText>) -> Result<FileRef> {
        self.save_file(&data, name).await
    }
}
fn decode(data: &WireText, allow_empty: bool) -> Result<Vec<u8>> {
    let failure = || {
        if allow_empty {
            contract::invalid_encoded_file()
        } else {
            contract::invalid_encoded_image()
        }
    };
    if data.0.is_empty() && !allow_empty {
        return Err(failure().into());
    }
    // A canonical encoding has only ASCII, required padding and zero discarded bits.
    let ascii: Vec<u8> = data
        .0
        .iter()
        .map(|&c| u8::try_from(c))
        .collect::<std::result::Result<_, _>>()
        .map_err(|_| failure())?;
    STANDARD.decode(ascii).map_err(|_| failure().into())
}
pub async fn admit_encoded_images(
    store: &impl ImageBatchAdmission,
    images: Vec<EncodedImage>,
) -> Result<Vec<AttachmentRef>> {
    store.save_images(decode_images(images)?).await
}

fn decode_images(images: Vec<EncodedImage>) -> Result<Vec<ImageInput>> {
    images
        .into_iter()
        .map(|image| {
            Ok(ImageInput {
                data: decode(&image.f_data, false)?,
                media_type: image.f_mediaType,
                name: image.f_name,
            })
        })
        .collect()
}

impl LocalAttachments {
    pub(crate) async fn admit_prompt_images(
        &self,
        encoded: Vec<EncodedImage>,
        stored_bytes: &[usize],
    ) -> Result<Vec<AttachmentRef>> {
        let inputs = decode_images(encoded)?;
        if !stored_bytes.is_empty() {
            let bytes = inputs
                .iter()
                .map(|input| input.data.len() as f64)
                .chain(stored_bytes.iter().map(|bytes| *bytes as f64))
                .sum();
            crate::raster::validate_message_image_totals(
                inputs.len() + stored_bytes.len(),
                bytes,
                self.image_limits(),
            )?;
        }
        if inputs.is_empty() {
            return Ok(Vec::new());
        }
        self.save_images(inputs).await
    }

    pub(crate) async fn save_prompt_image_stream<C: super::Chunks>(
        &self,
        chunks: &mut C,
        media_type: MediaType,
        name: MaybeMissing<WireText>,
        signal: &crate::atomic_write::AbortSignal,
    ) -> Result<(AttachmentRef, usize)> {
        let limits = self.image_limits();
        if !limits.f_mediaTypes.contains(&media_type) {
            return Err(crate::raster::failure(
                (
                    "UNSUPPORTED_IMAGE_TYPE",
                    "Image type is not accepted by this deployment.",
                ),
                None,
            ));
        }
        let limit = limits
            .f_maxImageBytes
            .get()
            .min(limits.f_maxMessageImageBytes.get());
        let mut data = Vec::new();
        while let Some(chunk) = chunks.next().await? {
            super::cancelled(Some(signal))?;
            let part = chunk.as_ref();
            if data.len().saturating_add(part.len()) as f64 > limit {
                return Err(crate::raster::failure(
                    (
                        "IMAGE_TOO_LARGE",
                        "Image exceeds the configured byte limit.",
                    ),
                    None,
                ));
            }
            data.extend_from_slice(part);
        }
        super::cancelled(Some(signal))?;
        let count = data.len();
        let reference = self
            .save_image_input(ImageInput {
                data,
                media_type,
                name,
            })
            .await?;
        super::cancelled(Some(signal))?;
        Ok((reference, count))
    }
}

pub async fn admit_encoded_file(store: &impl FileAdmission, file: EncodedFile) -> Result<FileRef> {
    let data = decode(&file.f_data, true)?;
    let name = match &file.f_name {
        MaybeMissing::Missing => None,
        MaybeMissing::Present(s) => Some(s),
    };
    store.save_file_bytes(data, name).await
}
