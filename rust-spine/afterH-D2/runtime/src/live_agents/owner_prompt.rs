//! Admission and background model execution for desktop-owned prompts.
use super::{
    uploaded_files::{StagedAttachment, StagedFiles},
    DeepSeekStep, LiveAgent, LiveAgents,
};
use crate::{
    agent_inbox_driver::{StepAdmission, StepProgress},
    assistant_attempt::AttemptFailure,
    attachment_store::{EncodedImage, LocalAttachments, StoreFailure},
    deepseek_messages::{DeepSeekApiKeyProvider, FinishReason},
    desktop_tasks::AgentView,
    read_image::MediaType,
    session_files::Header,
    session_inbox::{InboxTarget, QueueChange, QueueError},
    wire::{MaybeMissing, WireText},
    wire_records::port_types_ab8501ad3776::T_AdmittedPromptContentPart,
    workspaces::{session_is_archived, WorkspaceFile},
};
use serde::Deserialize;
use serde_json::value::{to_raw_value, RawValue};
use std::sync::Arc;
use tokio::sync::watch;

impl LiveAgents {
    pub async fn activate_owner_session(&self, header: &Header) -> Result<Arc<LiveAgent>, String> {
        let _activation = self.activation.lock().await;
        self.activate_serialized(header).await
    }

    pub(super) async fn activate_serialized(
        &self,
        header: &Header,
    ) -> Result<Arc<LiveAgent>, String> {
        if let Some(agent) = self.schedule_agent(&header.id) {
            return Ok(agent);
        }
        if self.state.lock().unwrap().closing {
            return Err("Agent registry is closing".into());
        }
        let sessions = self
            .sessions
            .as_ref()
            .ok_or("Live Session storage is unavailable")?;
        let (session, opened) = match sessions.bound(&header.id) {
            Some(session) => (session, false),
            None => (
                sessions
                    .open(header)?
                    .ok_or("Session cannot be opened for writing")?,
                true,
            ),
        };
        let result = self.enter_with_directory(
            &header.id,
            AgentView {
                id: header.id.clone(),
                status: "idle".into(),
                delegation_depth: header.delegation_depth,
                next_turn: 0,
                next_step: 0,
            },
            None,
            Some(session.clone()),
            header.cwd.clone(),
        );
        if result.is_err() && opened {
            sessions.dispose(&session).await?;
        }
        result
    }
}

pub enum OwnerPromptPart {
    Text {
        text: WireText,
    },
    Image {
        media_type: MediaType,
        data: WireText,
        name: MaybeMissing<WireText>,
    },
    File {
        receipt_id: WireText,
    },
}

/// `{type: 'text' | 'image' | 'file', ...}`. Read through a flat record:
/// serde's internally tagged enums buffer their fields, and `WireText`
/// (a captured `RawValue`) cannot be read back from that buffer.
impl<'de> Deserialize<'de> for OwnerPromptPart {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        #[derive(Deserialize)]
        struct Part {
            #[serde(rename = "type")]
            kind: String,
            text: Option<WireText>,
            #[serde(rename = "mediaType")]
            media_type: Option<MediaType>,
            data: Option<WireText>,
            #[serde(default)]
            name: MaybeMissing<WireText>,
            #[serde(rename = "receiptId")]
            receipt_id: Option<WireText>,
        }
        let part = Part::deserialize(deserializer)?;
        Ok(match part.kind.as_str() {
            "text" => Self::Text { text: part.text.ok_or_else(|| D::Error::missing_field("text"))? },
            "image" => Self::Image {
                media_type: part.media_type.ok_or_else(|| D::Error::missing_field("mediaType"))?,
                data: part.data.ok_or_else(|| D::Error::missing_field("data"))?,
                name: part.name,
            },
            "file" => Self::File { receipt_id: part.receipt_id.ok_or_else(|| D::Error::missing_field("receiptId"))? },
            other => return Err(D::Error::unknown_variant(other, &["text", "image", "file"])),
        })
    }
}

pub struct OwnerPrompt<'a> {
    pub request_id: &'a WireText,
    pub target: InboxTarget,
    pub content: Vec<OwnerPromptPart>,
    pub client_time_zone: Option<&'a WireText>,
}

pub struct PromptFailure {
    pub code: &'static str,
    pub message: String,
    pub reason: Option<String>,
}

impl PromptFailure {
    pub fn new(
        code: &'static str,
        message: impl Into<String>,
        reason: Option<String>,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            reason,
        }
    }

    pub(crate) fn busy(reason: impl Into<String>) -> Self {
        let reason = reason.into();
        Self::new("session/agent-busy", &reason, Some(reason.clone()))
    }

    pub(crate) fn attachment(reason: &str, message: impl Into<String>) -> Self {
        Self::new("session/attachment-invalid", message, Some(reason.into()))
    }
    pub(super) fn from_store(error: StoreFailure) -> Self {
        match error {
            StoreFailure::Attachment(error) => {
                let code = error
                    .field("code")
                    .map(|value| String::from_utf16_lossy(&value.0));
                Self::attachment(
                    code.as_deref().unwrap_or("ATTACHMENT_WRITE_FAILED"),
                    error.message_string(),
                )
            }
            _ => Self::new("gateway/internal", "Unable to save prompt attachment", None),
        }
    }

    pub(crate) fn file_not_staged() -> Self {
        Self::attachment("FILE_NOT_STAGED", "File was not uploaded for this session.")
    }
}

impl OwnerPromptPart {
    pub fn has_content(&self) -> bool {
        match self {
            Self::Text { text } => !crate::js_text::trim(&text.0).is_empty(),
            _ => true,
        }
    }
}

enum Slot {
    Text(WireText),
    InlineImage,
    Staged(StagedAttachment),
}

/// One prompt's content resolved against the staged uploads; the desktop's
/// spine Sessions (`desktop_sessions`) admit through it too.
pub(crate) struct Admission {
    slots: Vec<Slot>,
    encoded: Vec<EncodedImage>,
    pub(crate) receipt_ids: Vec<WireText>,
    pub(crate) previous_owners: Vec<WireText>,
    stored_image_bytes: Vec<usize>,
}

impl Admission {
    pub(crate) fn resolve(content: Vec<OwnerPromptPart>, staged: &StagedFiles) -> Result<Self, PromptFailure> {
        let mut admission = Self {
            slots: Vec::with_capacity(content.len()),
            encoded: Vec::new(),
            receipt_ids: Vec::new(),
            previous_owners: Vec::new(),
            stored_image_bytes: Vec::new(),
        };
        for part in content {
            let slot = match part {
                OwnerPromptPart::Text { text } => Slot::Text(text),
                OwnerPromptPart::Image {
                    media_type,
                    data,
                    name,
                } => {
                    admission.encoded.push(EncodedImage {
                        f_mediaType: media_type,
                        f_data: data,
                        f_name: name,
                    });
                    Slot::InlineImage
                }
                OwnerPromptPart::File { receipt_id } => {
                    let (attachment, owner) = staged
                        .get(&receipt_id)
                        .ok_or_else(PromptFailure::file_not_staged)?;
                    admission.receipt_ids.push(receipt_id);
                    admission.previous_owners.extend(owner.cloned());
                    if let StagedAttachment::Image { encoded_bytes, .. } = attachment {
                        admission.stored_image_bytes.push(*encoded_bytes);
                    }
                    Slot::Staged(attachment.clone())
                }
            };
            admission.slots.push(slot);
        }
        Ok(admission)
    }

    /// Whether the prompt carries an image (inline or a staged image upload).
    pub(crate) fn has_image(&self) -> bool {
        !self.encoded.is_empty() || !self.stored_image_bytes.is_empty()
    }

    pub(crate) async fn store_images(
        &mut self,
        attachments: Option<&LocalAttachments>,
        accepts_images: bool,
    ) -> Result<Vec<Box<RawValue>>, PromptFailure> {
        let mut refs = if self.encoded.is_empty() && self.stored_image_bytes.is_empty() {
            Vec::new().into_iter()
        } else {
            if !accepts_images {
                return Err(PromptFailure::attachment(
                    "MODEL_DOES_NOT_SUPPORT_IMAGES",
                    "The selected model does not support image input.",
                ));
            }
            let store = attachments.ok_or_else(|| {
                PromptFailure::attachment(
                    "ATTACHMENT_STORE_UNAVAILABLE",
                    "Attachment storage is unavailable",
                )
            })?;
            store
                .admit_prompt_images(std::mem::take(&mut self.encoded), &self.stored_image_bytes)
                .await
                .map_err(PromptFailure::from_store)?
                .into_iter()
        };
        std::mem::take(&mut self.slots)
            .into_iter()
            .map(|slot| {
                match slot {
                    Slot::Text(text) => to_raw_value(&T_AdmittedPromptContentPart::from_text(text)),
                    Slot::InlineImage => {
                        let image = refs.next().ok_or_else(|| {
                            PromptFailure::busy("Image batch returned an incomplete result")
                        })?;
                        to_raw_value(&T_AdmittedPromptContentPart::from_image(image))
                    }
                    Slot::Staged(attachment) => {
                        #[derive(serde::Serialize)]
                        struct Part<'a, T> {
                            #[serde(rename = "type")]
                            kind: &'static str,
                            attachment: &'a T,
                        }
                        match attachment {
                            StagedAttachment::File { file } => to_raw_value(&Part {
                                kind: "file",
                                attachment: file.as_ref(),
                            }),
                            StagedAttachment::Image { image, .. } => to_raw_value(&Part {
                                kind: "image",
                                attachment: image.as_ref(),
                            }),
                        }
                    }
                }
                .map_err(|error| PromptFailure::busy(error.to_string()))
            })
            .collect()
    }
}

pub enum QueueAction {
    Edit { content: Vec<Box<RawValue>> },
    Remove,
    Steer,
}

/// `{kind: 'edit', content} | {kind: 'remove'} | {kind: 'steer'}`, read
/// through a flat record (see [`OwnerPromptPart`]'s reader).
impl<'de> Deserialize<'de> for QueueAction {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use serde::de::Error;
        #[derive(Deserialize)]
        struct Action {
            kind: String,
            content: Option<Vec<Box<RawValue>>>,
        }
        let action = Action::deserialize(deserializer)?;
        Ok(match action.kind.as_str() {
            "edit" => Self::Edit { content: action.content.ok_or_else(|| D::Error::missing_field("content"))? },
            "remove" => Self::Remove,
            "steer" => Self::Steer,
            other => return Err(D::Error::unknown_variant(other, &["edit", "remove", "steer"])),
        })
    }
}

impl QueueAction {
    pub fn validate(&self) -> Result<(), PromptFailure> {
        let Self::Edit { content } = self else {
            return Ok(());
        };
        #[derive(Deserialize)]
        struct Block<'a> {
            #[serde(rename = "type")]
            kind: String,
            #[serde(borrow)]
            text: Option<&'a RawValue>,
        }
        let invalid = |error: serde_json::Error| {
            PromptFailure::new("gateway/input-invalid", error.to_string(), None)
        };
        let mut has_text = false;
        for raw in content {
            let block: Block<'_> = serde_json::from_str(raw.get()).map_err(invalid)?;
            if block.kind != "text" {
                return Err(PromptFailure::attachment(
                    "QUEUE_EDIT_NON_TEXT",
                    "queue edits accept text content only",
                ));
            }
            let raw = block.text.ok_or_else(|| {
                PromptFailure::new("gateway/input-invalid", "Missing queue text", None)
            })?;
            let text: WireText = serde_json::from_str(raw.get()).map_err(invalid)?;
            has_text |= !crate::js_text::trim(&text.0).is_empty();
        }
        if !has_text {
            return Err(PromptFailure::new(
                "gateway/bad-request",
                "queue edit content must include non-whitespace text",
                None,
            ));
        }
        Ok(())
    }
}

/// Own one caller-cancellable activity, independent of permanent Agent disposal.
#[derive(Default)]
pub(super) struct OwnerDrive(Option<Driver>);

struct Driver {
    stop: watch::Sender<bool>,
    wake: bool,
    wake_after_abort: bool,
}

impl OwnerDrive {
    fn begin(&mut self) -> watch::Receiver<bool> {
        let (stop, signal) = watch::channel(false);
        self.0 = Some(Driver {
            stop,
            wake: false,
            wake_after_abort: false,
        });
        signal
    }

    fn target(&self, requested: InboxTarget) -> InboxTarget {
        if self.0.as_ref().is_some_and(|driver| *driver.stop.borrow()) {
            InboxTarget::NextTurn
        } else {
            requested
        }
    }

    fn wake(&mut self) -> Option<watch::Receiver<bool>> {
        match &mut self.0 {
            Some(driver) => {
                if *driver.stop.borrow() {
                    driver.wake_after_abort = true;
                } else {
                    driver.wake = true;
                }
                None
            }
            None => Some(self.begin()),
        }
    }

    pub(super) fn cancel(&self) {
        if let Some(driver) = &self.0 {
            driver.stop.send_replace(true);
        }
    }

    fn finish(&mut self, finished: bool, has_pending: bool) -> Option<watch::Receiver<bool>> {
        let driver = self.0.take()?;
        if has_pending
            && (driver.wake_after_abort || finished && !*driver.stop.borrow() && driver.wake)
        {
            return Some(self.begin());
        }
        None
    }
}

impl LiveAgent {
    pub async fn update_queue(
        &self,
        id: &WireText,
        action: QueueAction,
    ) -> Result<(), PromptFailure> {
        action.validate()?;
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| PromptFailure::busy("Agent has no writable Session"))?;
        let _admission = self.prompt_admission.lock().await;
        let removed = {
            let mut owner = self.owner_drive.lock().unwrap();
            let edit_parts;
            let change = match &action {
                QueueAction::Edit { content } => {
                    edit_parts = content.iter().map(Box::as_ref).collect::<Vec<_>>();
                    QueueChange::Edit(&edit_parts)
                }
                QueueAction::Remove => QueueChange::Remove,
                QueueAction::Steer => QueueChange::Steer {
                    running: owner.0.is_some() && !self.is_idle(),
                    destination: owner.target(InboxTarget::NextStep),
                },
            };
            let removed = session
                .update_queue(id, change)
                .map_err(|error| match error {
                    QueueError::NotFound => PromptFailure::new(
                        "session/queue-item-not-found",
                        "queued item is no longer pending",
                        None,
                    ),
                    QueueError::SteerUnavailable => PromptFailure::new(
                        "session/steer-unavailable",
                        "current turn no longer accepts steering",
                        None,
                    ),
                    QueueError::Storage(message) => PromptFailure::busy(message),
                })?;
            if matches!(action, QueueAction::Steer) {
                // The steer guard above guarantees an existing activity.
                let _ = owner.wake();
            }
            removed
        };
        if let Some(request) = removed {
            self.uploads.lock().unwrap().retire_request(&request);
        }
        self.output.committed(
            session
                .flush_with_cursor()
                .await
                .map_err(PromptFailure::busy)?,
        );
        Ok(())
    }

    pub async fn accept_owner_prompt(
        self: &Arc<Self>,
        provider: Arc<DeepSeekApiKeyProvider>,
        workspace: WorkspaceFile,
        attachments: Option<LocalAttachments>,
        prompt: OwnerPrompt<'_>,
    ) -> Result<(), PromptFailure> {
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| PromptFailure::busy("Agent has no writable Session"))?;
        let _admission = self.prompt_admission.lock().await;
        if session
            .has_prompt_receipt(prompt.request_id)
            .map_err(PromptFailure::busy)?
        {
            return session.flush(None).await.map_err(PromptFailure::busy);
        }
        if session_is_archived(&workspace, session.id()).map_err(PromptFailure::busy)? {
            return Err(PromptFailure::busy(
                "Archived Session cannot accept a prompt",
            ));
        }
        let selected = session
            .selected_model()
            .map_err(PromptFailure::busy)?
            .or_else(|| provider.default_call_config())
            .ok_or_else(|| {
                PromptFailure::new(
                    "session/model-unavailable",
                    "Select an available model before sending a message.",
                    None,
                )
            })?;
        let resolved = provider.resolve(selected).map_err(|error| {
            PromptFailure::new("session/model-unavailable", error.message, Some(error.code))
        })?;
        let mut admission = {
            let mut staged = self.uploads.lock().unwrap();
            session.observed_prompts(|observed| staged.retire_observed(observed));
            Admission::resolve(prompt.content, &staged)?
        };
        let parts = admission
            .store_images(attachments.as_ref(), resolved.accepts_images())
            .await?;
        let parts = parts.iter().map(Box::as_ref).collect::<Vec<_>>();
        let wake = {
            let mut driver = self.owner_drive.lock().unwrap();
            if parts.is_empty()
                && (!matches!(prompt.target, InboxTarget::NextTurn) || driver.0.is_some())
            {
                return Err(PromptFailure::busy(
                    "NO_CONTINUABLE_FAILURE_OR_PENDING_INPUT",
                ));
            }
            session
                .accept_owner_prompt(
                    prompt.request_id,
                    driver.target(prompt.target),
                    &parts,
                    prompt.client_time_zone,
                    &admission.previous_owners,
                )
                .map_err(|error| {
                    if error == "FILE_NOT_STAGED" {
                        PromptFailure::file_not_staged()
                    } else {
                        PromptFailure::busy(error)
                    }
                })?;
            driver.wake()
        };
        self.uploads
            .lock()
            .unwrap()
            .bind(&admission.receipt_ids, prompt.request_id);
        if let Some(signal) = wake {
            let agent = self.clone();
            tokio::spawn(async move {
                agent
                    .run_owner_prompts(provider, workspace, attachments, signal)
                    .await;
            });
        }
        self.output.committed(
            session
                .flush_with_cursor()
                .await
                .map_err(PromptFailure::busy)?,
        );
        Ok(())
    }

    async fn run_owner_prompts(
        &self,
        provider: Arc<DeepSeekApiKeyProvider>,
        workspace: WorkspaceFile,
        attachments: Option<LocalAttachments>,
        signal: watch::Receiver<bool>,
    ) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let provider = &provider;
        let workspace = &workspace;
        let attachments = attachments.as_ref();
        let selection = &std::sync::Mutex::new(None);
        let runtime_context = provider.runtime_context(self.original_directory.as_ref());
        let local_files = provider.local_files();
        let tools: Vec<_> = local_files.into_iter()
            .flat_map(|files| files.definitions(attachments.is_some())).collect();
        let tools = tools.as_slice();
        let mut wake = Some(signal);
        while let Some(signal) = wake {
            let result = self
                .drive_inbox(
                    Some(signal.clone()),
                    |claim| {
                        let cancellation = signal.clone();
                        async move {
                            if session_is_archived(workspace, session.id())
                                .map_err(AttemptFailure::Settlement)?
                            {
                                return Ok(StepAdmission::Blocked);
                            }
                            let selected = session
                                .selected_model()
                                .map_err(AttemptFailure::Settlement)?
                                .or_else(|| provider.default_call_config())
                                .ok_or_else(|| AttemptFailure::Settlement("Session has no selected model".into()))?;
                            if let crate::runtime_context::Context::WorkingDirectory { original, default } = runtime_context {
                                crate::runtime_context::ensure_working_directory(session, original, default, || {
                                    *cancellation.borrow() || self.assistant_attempts.is_stopping()
                                }).await.map_err(AttemptFailure::Settlement)?;
                            }
                            let system_prompt = provider.assemble_system_prompt(&selected)
                                .map_err(AttemptFailure::Settlement)?;
                            *selection.lock().unwrap() = Some(selected);
                            Ok(StepAdmission::Enter {
                                messages: claim.messages,
                                system_prompt,
                            })
                        }
                    },
                    |turn, step| {
                        let cancellation = Some(signal.clone());
                        async move {
                            let selected = selection.lock().unwrap().take()
                                .ok_or_else(|| AttemptFailure::Settlement("Missing admitted model selection".into()))?;
                            let resolved = provider
                                .resolve(selected)
                                .map_err(AttemptFailure::Provider)?;
                            let identity = provider.user_id();
                            let output = self
                                .run_deepseek_step(
                                    DeepSeekStep {
                                        position: (turn, step),
                                        resolved: resolved.step_request(tools, false),
                                        route: resolved.route(),
                                        client: resolved.client(),
                                        retry_policy: provider.retry_policy(),
                                        attachments,
                                        image_settings: resolved.image_settings(),
                                        image_offload: provider.image_offload_enabled(),
                                        runtime_context,
                                        user_id: &identity,
                                        additional_headers: Default::default(),
                                        cancellation: cancellation.clone(),
                                    },
                                    || resolved.credential(),
                                    |_| None,
                                    |_| {},
                                    |_| {},
                                )
                                .await?;
                            Ok(match output.finish {
                                FinishReason::MaxTokens => StepProgress::MaxTokens,
                                FinishReason::Stop | FinishReason::ToolCalls => {
                                    if let (
                                        Some(files),
                                        crate::runtime_context::Context::WorkingDirectory { original, default },
                                        Some(stop),
                                    ) = (local_files, runtime_context, cancellation.as_ref()) {
                                        let cwd = session.working_directory().map_err(AttemptFailure::Settlement)?;
                                        let shutdown = self.assistant_attempts.shutdown_signal();
                                        let config = resolved.step_request(tools, false).config;
                                        let image = attachments.map(|store| crate::read_tool::native::ImageRoute {
                                            store: store.clone(),
                                            provider: config.f_provider.clone(),
                                            model: config.f_model.clone(),
                                            accepts_images: resolved.accepts_images(),
                                        });
                                        if files.run(
                                            session, (turn, step), &output.content, cwd.as_ref().or(original).unwrap_or(default),
                                            image.as_ref(), stop, &shutdown,
                                        ).await.map_err(AttemptFailure::Settlement)? {
                                            self.output.committed(session.flush_with_cursor().await
                                                .map_err(AttemptFailure::Settlement)?);
                                            return Ok(StepProgress::Continue);
                                        }
                                    }
                                    StepProgress::Completed
                                }
                            })
                        }
                    },
                )
                .await;
            if let Ok(cursor) = session.flush_with_cursor().await {
                self.output.committed(cursor);
            }
            wake = {
                let mut driver = self.owner_drive.lock().unwrap();
                let pending = !self.assistant_attempts.is_stopping()
                    && session.inbox().is_ok_and(|inbox| inbox.has_pending());
                driver.finish(result.is_ok(), pending)
            };
            if let Err(error) = result {
                if !*signal.borrow() && !self.assistant_attempts.is_stopping() {
                    eprintln!("Session prompt driver: {error}");
                    self.publish_error(error.to_string());
                }
            }
        }
    }
}
