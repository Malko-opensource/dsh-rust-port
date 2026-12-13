//! Opaque staged upload receipts live with their exact Agent and Session.
use super::{owner_prompt::PromptFailure, LiveAgent};
use crate::{
    atomic_write::AbortSignal,
    attachment_store::{admit_encoded_file, Chunks, EncodedFile, FileRef, LocalAttachments},
    read_image::{AttachmentRef, MediaType},
    wire::WireText,
};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, sync::Arc};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EncodedUpload {
    data: WireText,
    name: Option<WireText>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UploadValue {
    receipt_id: WireText,
    #[serde(flatten)]
    attachment: StagedAttachment,
}

#[derive(Clone, Serialize)]
#[serde(untagged)]
pub enum StagedAttachment {
    File {
        #[serde(serialize_with = "serialize_shared")]
        file: Arc<FileRef>,
    },
    Image {
        #[serde(serialize_with = "serialize_shared")]
        image: Arc<AttachmentRef>,
        #[serde(skip)]
        encoded_bytes: usize,
    },
}

fn serialize_shared<T: Serialize, S: serde::Serializer>(
    value: &Arc<T>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    value.as_ref().serialize(serializer)
}

#[derive(Default)]
pub(crate) struct StagedFiles(HashMap<WireText, StagedFile>);

struct StagedFile {
    attachment: StagedAttachment,
    owner: Option<WireText>,
}

impl StagedFiles {
    pub(crate) fn stage(&mut self, attachment: StagedAttachment) -> UploadValue {
        let receipt_id = WireText::from(uuid::Uuid::new_v4().to_string().as_str());
        self.0.insert(
            receipt_id.clone(),
            StagedFile {
                attachment: attachment.clone(),
                owner: None,
            },
        );
        UploadValue {
            receipt_id,
            attachment,
        }
    }

    pub(crate) fn get(&self, id: &WireText) -> Option<(&StagedAttachment, Option<&WireText>)> {
        self.0
            .get(id)
            .map(|entry| (&entry.attachment, entry.owner.as_ref()))
    }

    pub(crate) fn bind(&mut self, ids: &[WireText], request_id: &WireText) {
        for id in ids {
            if let Some(entry) = self.0.get_mut(id) {
                entry.owner = Some(request_id.clone());
            }
        }
    }

    /// Bind `ids` to `request_id`, returning their previous owners for
    /// [`Self::restore`].
    pub(crate) fn bind_returning(&mut self, ids: &[WireText], request_id: &WireText) -> Vec<(WireText, Option<WireText>)> {
        let previous = ids
            .iter()
            .filter_map(|id| self.0.get(id).map(|entry| (id.clone(), entry.owner.clone())))
            .collect();
        self.bind(ids, request_id);
        previous
    }

    /// Put back the owners [`Self::bind_returning`] replaced.
    pub(crate) fn restore(&mut self, previous: Vec<(WireText, Option<WireText>)>) {
        for (id, owner) in previous {
            if let Some(entry) = self.0.get_mut(&id) {
                entry.owner = owner;
            }
        }
    }

    pub(super) fn retire_request(&mut self, request: &WireText) {
        self.0
            .retain(|_, entry| entry.owner.as_ref() != Some(request));
    }

    pub(crate) fn retire_observed(&mut self, is_observed: &dyn Fn(&WireText) -> bool) {
        self.0
            .retain(|_, entry| !entry.owner.as_ref().is_some_and(is_observed));
    }
}

/// Save one encoded file upload (no Agent state).
pub(crate) async fn admit_file(attachments: &LocalAttachments, upload: EncodedUpload) -> Result<StagedAttachment, PromptFailure> {
    let request = EncodedFile {
        f_data: upload.data,
        f_name: upload
            .name
            .map_or(Default::default(), crate::wire::MaybeMissing::Present),
    };
    let file = admit_encoded_file(attachments, request)
        .await
        .map_err(PromptFailure::from_store)?;
    Ok(StagedAttachment::File { file: Arc::new(file) })
}

/// Save one streamed upload: an image when `media_type` names one, else a
/// file (no Agent state).
pub(crate) async fn admit_stream<C: Chunks>(
    attachments: &LocalAttachments,
    chunks: &mut C,
    name: Option<WireText>,
    media_type: Option<MediaType>,
    signal: &AbortSignal,
) -> Result<StagedAttachment, PromptFailure> {
    Ok(match media_type {
        Some(media_type) => {
            let name = name.map_or(Default::default(), crate::wire::MaybeMissing::Present);
            let (image, encoded_bytes) = attachments
                .save_prompt_image_stream(chunks, media_type, name, signal)
                .await
                .map_err(PromptFailure::from_store)?;
            StagedAttachment::Image {
                image: Arc::new(image),
                encoded_bytes,
            }
        }
        None => {
            let file = attachments
                .save_file_stream(chunks, name.as_ref(), Some(signal))
                .await
                .map_err(PromptFailure::from_store)?;
            StagedAttachment::File {
                file: Arc::new(file),
            }
        }
    })
}

impl LiveAgent {
    pub async fn upload_owner_file(
        &self,
        attachments: &LocalAttachments,
        upload: EncodedUpload,
    ) -> Result<UploadValue, PromptFailure> {
        let attachment = admit_file(attachments, upload).await?;
        self.stage_uploaded(attachment, None).await
    }

    pub async fn upload_owner_stream<C: Chunks>(
        &self,
        attachments: &LocalAttachments,
        chunks: &mut C,
        name: Option<WireText>,
        media_type: Option<MediaType>,
        signal: &AbortSignal,
    ) -> Result<UploadValue, PromptFailure> {
        let attachment = admit_stream(attachments, chunks, name, media_type, signal).await?;
        self.stage_uploaded(attachment, Some(signal)).await
    }

    async fn stage_uploaded(
        &self,
        attachment: StagedAttachment,
        signal: Option<&AbortSignal>,
    ) -> Result<UploadValue, PromptFailure> {
        let _admission = self.prompt_admission.lock().await;
        if signal.is_some_and(|signal| signal.reason().is_some()) {
            return Err(PromptFailure::busy("File upload cancelled"));
        }
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| PromptFailure::busy("Agent has no writable Session"))?;
        if self.assistant_attempts.is_stopping() {
            return Err(PromptFailure::busy("Session was disposed during upload"));
        }
        let mut staged = self.uploads.lock().unwrap();
        session.observed_prompts(|observed| staged.retire_observed(observed));
        Ok(staged.stage(attachment))
    }
}
