//! The desktop's owner Session commands over the plugin root's spine Agents
//! (desktop-on-plugin_host, stage 2): `session/create`, `session/prompt`,
//! `session/cancel`, `session/selectModel`, the file uploads a prompt
//! consumes, and the Session host's resume/roster (`SessionAgents`).
//!
//! Design note (original 841f76d → Rust):
//! - packages/api/session-controller/src/commands.ts (`create`, `prompt`,
//!   `selectModel`, `cancel`) and agent.ts (`resolveAgent`, `createSession`)
//!   run over `ctx.agents`; here they run over the root's
//!   [`Agents`](crate::plugins::agent_loop::Agents): a cold Session resumes
//!   (`agents.resume`), a new one is created (`agents.create`), a prompt is
//!   `agent.followup`/`agent.steer` of the owner's user message, cancel is
//!   `agent.cancel(user, keepInbox)`, a selection is `agent.model.select`.
//!   The agent loop, its model route (`llm` → `deepseek-official`) and tools
//!   are the root's: `LiveAgents`' own DeepSeek step is not used for these
//!   Sessions.
//! - Kept from the desktop's `LiveAgents` port (same observable answers):
//!   the location rules of `create` (`owner_location`), blank Session reuse,
//!   the archived-Session refusal, the prompt receipt (`rpcId`) recovery read
//!   from the live log, the staged-upload admission (`Admission`), the model
//!   checks of the desktop's API-key route (`DeepSeekApiKeyProvider`: the
//!   default selection, catalog validation and default persistence, the
//!   port of `agentDefaultModel`) and the error codes.
//! - `session/updateQueue` (commands.ts `updateQueue`): edit / remove / steer
//!   of a queued item through `Agent::update_queue`.
//! - Schedule reminders written through the Session writer: [`Self::wake`]
//!   starts the Agent, and [`Self::running_view`] lets the schedule hold a
//!   delivery while its Agent runs.
//! - Not here (still `LiveAgents`, listed in the stage report): local job
//!   owners, the quit roster and the history output lease.
use crate::{
    attachment_store::LocalAttachments,
    deepseek_messages::DeepSeekApiKeyProvider,
    live_agents::{Admission, OwnerPrompt, PromptFailure, StagedAttachment, StagedFiles, UploadValue},
    plugin_host::registries::{
        agents::{AgentMeta, AgentOptions, CreateAgentOptions, ModelSelection, ResumeAgentOptions},
        AgentHandle, AgentStatusKind,
    },
    plugin_host::registries::llm::Llm,
    plugin_host::{BoxFuture, Context},
    plugins::agent_loop::{Agent, Agents},
    session_files::{Header, SessionReader},
    session_inbox::{InboxMessage, InboxTarget},
    wire::{MaybeMissing, WireText},
    wire_records::port_types_bff8ad47a5fd::{T_ModelSelection, T_SessionCreateRequest, T_SessionCreateValue},
    workspaces::{self, session_is_archived, WorkspaceFile},
};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Owner Sessions on the spine.
pub struct DesktopSessions {
    /// The root context: owner of the Agents created or resumed here.
    ctx: Context,
    agents: Arc<Agents>,
    llm: Arc<Llm>,
    store: Arc<dyn SessionReader>,
    /// Serializes resolve/create (the original's activation lock).
    activation: tokio::sync::Mutex<()>,
    /// Serializes prompt admission, uploads and selection per Session.
    admissions: Mutex<HashMap<WireText, Arc<tokio::sync::Mutex<()>>>>,
    /// Staged upload receipts per Session.
    uploads: Mutex<HashMap<WireText, StagedFiles>>,
    /// The Sessions whose Agent is running, kept by `agent/status` on the
    /// runtime thread; read from the schedule driver's thread.
    running: Arc<Mutex<std::collections::HashSet<WireText>>>,
}

fn busy(reason: impl Into<String>) -> PromptFailure {
    PromptFailure::busy(reason)
}

impl DesktopSessions {
    /// Over the root's `agents` and `sessionPersistence`.
    pub fn new(ctx: &Context) -> Result<Arc<Self>, String> {
        let agents = ctx.get::<Agents>("agents").ok_or("the agents service is unavailable")?;
        let llm = ctx.get::<Llm>("llm").ok_or("the llm service is unavailable")?;
        let persistence = ctx
            .get::<crate::plugins::session_persistence_jsonl::SessionPersistence>("sessionPersistence")
            .ok_or("the sessionPersistence service is unavailable")?;
        let running = Arc::new(Mutex::new(std::collections::HashSet::new()));
        {
            let status_running = running.clone();
            ctx.on::<crate::plugin_host::registries::agents::AgentStatus>(Arc::new(
                move |agent: &crate::plugin_host::registries::AgentRef, status: &str| {
                    let id = WireText::from(agent.id().as_str());
                    let mut running = status_running.lock().unwrap();
                    if status == AgentStatusKind::Running.as_str() {
                        running.insert(id);
                    } else {
                        running.remove(&id);
                    }
                },
            ))?;
            let disposed_running = running.clone();
            ctx.on::<crate::plugin_host::registries::agents::AgentDisposed>(Arc::new(
                move |agent: &crate::plugin_host::registries::AgentRef| {
                    disposed_running.lock().unwrap().remove(&WireText::from(agent.id().as_str()));
                },
            ))?;
        }
        Ok(Arc::new(Self {
            ctx: ctx.clone(),
            agents,
            llm,
            store: persistence.store.clone(),
            activation: tokio::sync::Mutex::default(),
            admissions: Mutex::default(),
            uploads: Mutex::default(),
            running,
        }))
    }

    /// Whether the Agent of a Session is running, readable off the runtime
    /// thread (a snapshot kept by `agent/status`, not the Agent itself).
    pub fn running_view(&self) -> Arc<dyn Fn(&WireText) -> bool + Send + Sync> {
        let running = self.running.clone();
        Arc::new(move |id: &WireText| running.lock().unwrap().contains(id))
    }

    /// `session/updateQueue` on a resolved Agent (commands.ts `updateQueue`
    /// after resolution): edit, remove or steer the queued item `item`.
    pub async fn update_queue(
        &self,
        agent: &Arc<Agent>,
        item: &WireText,
        action: crate::live_agents::QueueAction,
    ) -> Result<(), PromptFailure> {
        use crate::session_inbox::QueueError;
        action.validate()?;
        let id = agent.session().id().clone();
        let lock = self.admission(&id);
        let _admission = lock.lock().await;
        let removed = agent.update_queue(item, &action).map_err(|error| match error {
            QueueError::NotFound => {
                PromptFailure::new("session/queue-item-not-found", "queued item is no longer pending", None)
            }
            QueueError::SteerUnavailable => {
                PromptFailure::new("session/steer-unavailable", "current turn no longer accepts steering", None)
            }
            QueueError::Storage(message) => busy(message),
        })?;
        if let Some(request) = removed {
            // `fileUploads.retirePrompt` for a removed owner prompt.
            self.uploads.lock().unwrap().entry(id).or_default().retire_request(&request);
        }
        Ok(())
    }

    fn admission(&self, id: &WireText) -> Arc<tokio::sync::Mutex<()>> {
        self.admissions.lock().unwrap().entry(id.clone()).or_default().clone()
    }

    /// The live Agent of `id`, if one is registered.
    pub fn get(&self, id: &WireText) -> Option<Arc<Agent>> {
        self.agents.get(&String::from_utf16_lossy(&id.0))
    }

    /// `resolveAgent`: the registered Agent, else resume the stored Session
    /// with the default selection as its loop options.
    pub async fn resolve(&self, header: &Header, default: Option<ModelSelection>) -> Result<Arc<Agent>, String> {
        let _activation = self.activation.lock().await;
        self.resolve_serialized(header, default).await
    }

    async fn resolve_serialized(&self, header: &Header, default: Option<ModelSelection>) -> Result<Arc<Agent>, String> {
        if let Some(agent) = self.get(&header.id) {
            return Ok(agent);
        }
        let options = ResumeAgentOptions {
            session_id: String::from_utf16_lossy(&header.id.0),
            agent_options: agent_options(default),
            ..ResumeAgentOptions::default()
        };
        self.agents.resume_with(&self.ctx, options).await
    }

    /// `session/create` (commands.ts `create`, agent.ts `createSession`).
    pub async fn create(
        &self,
        workspace_file: Option<&WorkspaceFile>,
        request: T_SessionCreateRequest,
        default: Option<ModelSelection>,
    ) -> Result<T_SessionCreateValue, PromptFailure> {
        let failure = |message: String| PromptFailure::new("gateway/internal", message, None);
        let preset = match request.f_agentPreset {
            MaybeMissing::Present(value) => Some(value),
            MaybeMissing::Missing => None,
        };
        let wanted = match request.f_sessionId {
            MaybeMissing::Present(value) => Some(value.value().clone()),
            MaybeMissing::Missing => None,
        };
        let explicit = match request.f_cwd {
            MaybeMissing::Present(value) => Some(value),
            MaybeMissing::Missing => None,
        };
        let (workspace, canonical, cwd) =
            crate::live_agents::owner_location(workspace_file, request.f_workspaceId, explicit)?;
        let _activation = self.activation.lock().await;
        let existing = wanted
            .as_ref()
            .map(|id| self.store.workspace_file_session(id, false))
            .transpose()
            .map_err(failure)?
            .flatten()
            .map(|(header, _)| header);
        if let Some(header) = &existing {
            if header.origin.as_deref() == Some("subagent") {
                return Err(busy("Session is owned by subagent routing"));
            }
            let previous = header
                .cwd
                .as_ref()
                .and_then(|cwd| workspaces::input_path(&cwd.0).ok())
                .and_then(|path| dunce::canonicalize(path).ok());
            if previous.as_ref() != Some(&canonical) {
                return Err(PromptFailure::new("session/conflict", "The Session owns a different working directory", None));
            }
            let belongs = workspace.as_ref().is_none_or(|(_, view)| view.session_ids.contains(&header.id));
            let archived = workspace_file
                .map(|file| session_is_archived(file, &header.id))
                .transpose()
                .map_err(failure)?
                .unwrap_or(false);
            if belongs && !archived {
                let agent = self.resolve_serialized(header, default.clone()).await.map_err(busy)?;
                if !agent.session().has_started_turn().map_err(failure)? {
                    if preset.is_some() {
                        return Err(PromptFailure::new(
                            "agent-preset/conflict",
                            "The Session preset cannot be changed in this deployment",
                            None,
                        ));
                    }
                    return Ok(T_SessionCreateValue {
                        f_sessionId: header.id.clone().into(),
                        f_agentPreset: header.agent_preset.clone().map_or(MaybeMissing::Missing, MaybeMissing::Present),
                    });
                }
            }
        }
        let id = match (existing, wanted) {
            (None, Some(id)) => id,
            _ => WireText::from(format!("session-{}", uuid::Uuid::new_v4()).as_str()),
        };
        let options = CreateAgentOptions {
            session_id: String::from_utf16_lossy(&id.0),
            meta: AgentMeta { cwd: Some(String::from_utf16_lossy(&cwd.0)), ..AgentMeta::default() },
            agent_options: agent_options(default),
            ..CreateAgentOptions::default()
        };
        let agent = self.agents.create_with(&self.ctx, options).await.map_err(busy)?;
        // The header is durable before `create` answers (the Session lists
        // and resolves at once).
        agent.session().flush(None).await.map_err(busy)?;
        if let Some((file, view)) = workspace {
            let header = self
                .store
                .workspace_file_session(&id, false)
                .map_err(failure)?
                .map(|(header, _)| header)
                .ok_or_else(|| failure("the created Session has no stored header".into()))?;
            workspaces::attach_created_session(file, &view.workspace_id, &header).map_err(|error| {
                PromptFailure::new("session/workspace-attach-failed", error, Some(String::from_utf16_lossy(&id.0)))
            })?;
        }
        Ok(T_SessionCreateValue { f_sessionId: id.into(), f_agentPreset: MaybeMissing::Missing })
    }

    /// `session/prompt` (commands.ts `prompt`): admit the owner's content as
    /// a user message on the resolved Agent.
    pub async fn prompt(
        &self,
        agent: &Arc<Agent>,
        provider: Option<&DeepSeekApiKeyProvider>,
        workspace: &WorkspaceFile,
        attachments: Option<&LocalAttachments>,
        prompt: OwnerPrompt<'_>,
    ) -> Result<(), PromptFailure> {
        let session = agent.session().clone();
        let id = session.id().clone();
        let admission_lock = self.admission(&id);
        let _admission = admission_lock.lock().await;
        if session.has_prompt_receipt(prompt.request_id).map_err(busy)? {
            return Ok(());
        }
        if session_is_archived(workspace, &id).map_err(busy)? {
            return Err(busy("Archived Session cannot accept a prompt"));
        }
        let selected = agent
            .current_selection()
            .or_else(|| provider.and_then(default_selection))
            .ok_or_else(|| {
                PromptFailure::new("session/model-unavailable", "Select an available model before sending a message.", None)
            })?;
        // The desktop's API-key route keeps its own resolution (catalog,
        // image capability); any other route of the root (the account route)
        // answers through `llm` (commands.ts: `llm.resolveModelInfo`).
        let api_key_route = provider.filter(|provider| provider.route_id() == selected.provider);
        let accepts_images = match api_key_route {
            Some(provider) => provider
                .resolve(call_config(&selected))
                .map_err(|error| PromptFailure::new("session/model-unavailable", error.message, Some(error.code)))?
                .accepts_images(),
            None => true,
        };
        let mut admission = {
            let mut uploads = self.uploads.lock().unwrap();
            let staged = uploads.entry(id.clone()).or_default();
            session.observed_prompts(|observed| staged.retire_observed(observed));
            Admission::resolve(prompt.content, staged)?
        };
        let accepts_images = if api_key_route.is_none() && admission.has_image() {
            let info = self
                .llm
                .resolve_model_info(&selected.provider, &selected.model, &crate::plugin_host::registries::never())
                .map_err(|failure| busy(format!("prompt rejected: {}", failure.message)))?;
            info.input_modalities.as_ref().is_none_or(|modalities| modalities.iter().any(|kind| kind == "image"))
        } else {
            accepts_images
        };
        let parts = admission.store_images(attachments, accepts_images).await?;
        let parts: Vec<&serde_json::value::RawValue> = parts.iter().map(Box::as_ref).collect();
        // Admission ran across an await: a concurrent retry of the same
        // request may have been accepted meanwhile.
        if session.has_prompt_receipt(prompt.request_id).map_err(busy)? {
            return Ok(());
        }
        let mut observed_owner = false;
        session.observed_prompts(|observed| {
            observed_owner = admission.previous_owners.iter().any(|owner| observed(owner));
        });
        if observed_owner {
            return Err(PromptFailure::file_not_staged());
        }
        if parts.is_empty() && !self.can_continue(agent, prompt.target)? {
            return Err(busy("NO_CONTINUABLE_FAILURE_OR_PENDING_INPUT"));
        }
        if self.get(&id).is_none_or(|current| !Arc::ptr_eq(&current, agent)) {
            return Err(PromptFailure::new(
                "session/not-found",
                format!("session \"{}\" was disposed during prompt admission", String::from_utf16_lossy(&id.0)),
                None,
            ));
        }
        let message = InboxMessage::owner_prompt(prompt.request_id, &parts, prompt.client_time_zone).map_err(busy)?;
        let message: serde_json::Value = serde_json::from_str(message.json().get()).map_err(|error| busy(error.to_string()))?;
        // The receipts belong to this request before the message can be
        // observed (`fileUploads.bindPrompt` before delivery, commit after).
        let previous =
            self.uploads.lock().unwrap().entry(id.clone()).or_default().bind_returning(&admission.receipt_ids, prompt.request_id);
        let delivered = match prompt.target {
            InboxTarget::NextStep => agent.steer(message),
            InboxTarget::NextTurn => agent.followup(message),
        };
        if let Err(reason) = delivered {
            self.uploads.lock().unwrap().entry(id).or_default().restore(previous);
            return Err(busy(format!("prompt rejected: {reason}")));
        }
        Ok(())
    }

    /// An empty prompt continues a failed generation only while queued,
    /// eligible on the log, and nothing user-sourced is pending
    /// (commands.ts `prompt`, empty content).
    fn can_continue(&self, agent: &Arc<Agent>, target: InboxTarget) -> Result<bool, PromptFailure> {
        if !matches!(target, InboxTarget::NextTurn) || agent.status() == AgentStatusKind::Running {
            return Ok(false);
        }
        let session = agent.session();
        if !session.can_continue_prompt().map_err(busy)? {
            return Ok(false);
        }
        let inbox = session.inbox().map_err(busy)?;
        Ok(inbox.queue(InboxTarget::NextTurn).is_empty()
            && !inbox.queue(InboxTarget::NextStep).iter().any(InboxMessage::is_user_prompt))
    }

    /// Wake the Agent of `id` (a reminder was written to its inbox through
    /// the shared writer). A stored Session no Agent holds is resumed first
    /// (`resolveAgent`), so its queued reminder is consumed; `false` when no
    /// such Session exists.
    pub fn wake(self: &Arc<Self>, id: &WireText) -> bool {
        if let Some(agent) = self.get(id) {
            agent.wake();
            return true;
        }
        let header = match self.store.workspace_file_session(id, false) {
            Ok(Some((header, _))) => header,
            Ok(None) => return false,
            Err(error) => {
                self.ctx.warn(format!("Schedule reminder could not read its Session: {error}"));
                return false;
            }
        };
        let this = self.clone();
        crate::plugin_host::Invocation::spawn(async move {
            match this.resolve(&header, None).await {
                Ok(agent) => agent.wake(),
                Err(error) => this.ctx.warn(format!("Schedule reminder could not resume its Session: {error}")),
            }
        });
        true
    }

    /// `session/cancel`: cancel the running turn, keeping the inbox;
    /// `false` when no Agent is registered for `id`.
    pub fn cancel(&self, id: &WireText) -> Result<bool, String> {
        let Some(agent) = self.get(id) else { return Ok(false) };
        agent.cancel(crate::agent_inbox_driver::CancelCause::User, true)?;
        Ok(true)
    }

    /// `session/selectModel`: validate against the desktop route's catalog,
    /// record on the Agent, save the default in the background.
    pub async fn select_model(
        &self,
        agent: &Arc<Agent>,
        provider: Option<&DeepSeekApiKeyProvider>,
        choice: &T_ModelSelection,
    ) -> Result<(), PromptFailure> {
        let lock = self.admission(agent.session().id());
        let _admission = lock.lock().await;
        let selected = selection(choice);
        match provider.filter(|provider| provider.route_id() == selected.provider) {
            Some(provider) => provider
                .validate_selection(choice)
                .map_err(|error| PromptFailure::new("session/model-unavailable", error.message, Some(error.code)))?,
            // Another route of the root: `requireModel` (commands.ts).
            None => {
                let listed = self
                    .llm
                    .is_model_in_catalog(&selected.provider, &selected.model)
                    .await
                    .map_err(|failure| PromptFailure::new("session/model-unavailable", failure.message, None))?;
                if !listed {
                    return Err(PromptFailure::new(
                        "session/model-unavailable",
                        "Select an available model before sending a message.",
                        None,
                    ));
                }
                // `llm.resolveCallConfig(selected)`: e.g. an unsupported effort.
                let config = crate::plugin_host::registries::llm::CallConfig {
                    provider: selected.provider.clone(),
                    model: selected.model.clone(),
                    reasoning_effort: selected.reasoning_effort.clone(),
                    max_tokens: None,
                };
                self.llm
                    .resolve_call_config(&config, &crate::plugin_host::registries::never())
                    .map_err(|failure| PromptFailure::new("session/model-unavailable", failure.message, None))?;
            }
        }
        agent.select_model(&selected).map_err(busy)?;
        // `agentDefaultModel.saveSelection` (the desktop's port of it lives on the API-key route).
        if let Some(Err(error)) = provider.map(|provider| provider.save_default_model(choice)) {
            eprintln!("Unable to queue the profile default model selection: {error}");
        }
        Ok(())
    }

    /// Save one encoded file upload (any thread; no Agent state).
    pub async fn admit_file(attachments: &LocalAttachments, upload: crate::live_agents::EncodedUpload) -> Result<StagedAttachment, PromptFailure> {
        crate::live_agents::admit_file(attachments, upload).await
    }

    /// Save one streamed upload (any thread; no Agent state).
    pub async fn admit_stream<C: crate::attachment_store::Chunks>(
        attachments: &LocalAttachments,
        chunks: &mut C,
        name: Option<WireText>,
        media_type: Option<crate::read_image::MediaType>,
        signal: &crate::atomic_write::AbortSignal,
    ) -> Result<StagedAttachment, PromptFailure> {
        crate::live_agents::admit_stream(attachments, chunks, name, media_type, signal).await
    }

    /// Stage one saved upload for the Session's next prompt (host thread).
    pub async fn stage_upload(&self, agent: &Arc<Agent>, attachment: StagedAttachment) -> Result<UploadValue, PromptFailure> {
        let session = agent.session().clone();
        let lock = self.admission(session.id());
        let _admission = lock.lock().await;
        if self.get(session.id()).is_none_or(|current| !Arc::ptr_eq(&current, agent)) {
            return Err(busy("Session was disposed during upload"));
        }
        let mut uploads = self.uploads.lock().unwrap();
        let staged = uploads.entry(session.id().clone()).or_default();
        session.observed_prompts(|observed| staged.retire_observed(observed));
        Ok(staged.stage(attachment))
    }
}

/// The resolved Session host roster/resume over the spine.
pub struct SpineSessionAgents {
    pub sessions: Arc<DesktopSessions>,
    /// The default selection for a resumed Session's loop options.
    pub default: Arc<dyn Fn() -> Option<ModelSelection> + Send + Sync>,
}

impl crate::plugins::session_host::SessionAgents for SpineSessionAgents {
    fn facts(&self) -> Vec<(WireText, bool)> {
        self.sessions
            .agents
            .list()
            .into_iter()
            .map(|agent| (WireText::from(agent.id().as_str()), agent.status() == AgentStatusKind::Running))
            .collect()
    }
    fn resume<'a>(&'a self, header: &'a Header) -> BoxFuture<'a, Result<(), String>> {
        Box::pin(async move { self.sessions.resolve(header, (self.default)()).await.map(drop) })
    }
}

/// The `sessionController` service of the desktop root (the Web Session
/// controller is served by the shell): agent.ts `resolveAgent`.
impl crate::plugins::leaves2::tool_session_control::SessionController for SpineSessionAgents {
    fn resolve_agent(
        &self,
        id: &str,
    ) -> BoxFuture<'static, Result<crate::plugin_host::registries::AgentRef, crate::plugins::leaves2::tool_session_control::ControllerError>> {
        use crate::plugins::leaves2::tool_session_control::{ControllerError, INTERNAL};
        let (sessions, default, id) = (self.sessions.clone(), self.default.clone(), id.to_owned());
        // The resume runs in its own task: a caller that stops waiting (a
        // cancelled tool call) drops only its wait, never the restoration
        // (agent.ts keeps the shared resume in `resumes`).
        let failed = format!("resume failed for session \"{id}\"");
        let resolution = crate::plugin_host::Invocation::spawn(async move { sessions.resolve_agent(&id, default()).await });
        Box::pin(async move {
            resolution.await.unwrap_or_else(|error| Err(ControllerError::new(INTERNAL, format!("{failed}: Error: {error}"))))
        })
    }
}

impl DesktopSessions {
    /// agent.ts `liveAgent`: the registered Agent, refused when subagent
    /// routing owns its Session.
    fn live_agent(
        &self,
        id: &str,
    ) -> Option<Result<crate::plugin_host::registries::AgentRef, crate::plugins::leaves2::tool_session_control::ControllerError>> {
        use crate::plugins::leaves2::tool_session_control::ControllerError;
        let agent = self.agents.get(id)?;
        Some(if agent.header()["origin"] == "subagent" {
            Err(ControllerError::subagent_owned(id))
        } else {
            Ok(agent as crate::plugin_host::registries::AgentRef)
        })
    }

    /// agent.ts `resolveAgent(sessionId)`: the live Agent, else resume the
    /// stored ordinary Session (deduplicated by the activation lock of
    /// [`DesktopSessions::resolve`]) with `default` as its loop options.
    /// Failures carry the controller's codes: `session/not-found`,
    /// `session/agent-busy` (subagent routing owns it),
    /// `session/writer-held` (`SessionAlreadyOwnedError`), and
    /// `gateway/internal` for any other resume failure.
    pub async fn resolve_agent(
        &self,
        id: &str,
        default: Option<ModelSelection>,
    ) -> Result<crate::plugin_host::registries::AgentRef, crate::plugins::leaves2::tool_session_control::ControllerError> {
        use crate::plugins::leaves2::tool_session_control::{ControllerError, INTERNAL, WRITER_HELD};
        if let Some(found) = self.live_agent(id) {
            return found;
        }
        let wire = WireText::from(id);
        let header = match self.store.workspace_file_session(&wire, false) {
            Ok(Some((header, _))) if header.cwd.is_some() => header,
            Ok(_) => return Err(ControllerError::not_found(id)),
            Err(error) => {
                return Err(ControllerError::new(INTERNAL, format!("resume failed for session \"{id}\": Error: {error}")))
            }
        };
        if header.origin.as_deref() == Some("subagent") {
            return Err(ControllerError::subagent_owned(id));
        }
        match self.resolve(&header, default).await {
            // A shared resume can publish an identity subagent routing
            // adopts; the live ownership policy applies again.
            Ok(agent) => self.live_agent(id).unwrap_or(Ok(agent)),
            Err(error) => {
                if let Some(found) = self.live_agent(id) {
                    return found;
                }
                let owned = crate::error_classes::port_errors_9433e41f428d::SessionAlreadyOwnedError(&wire).message_string();
                if error == owned {
                    return Err(ControllerError::new(WRITER_HELD, error));
                }
                Err(ControllerError::new(INTERNAL, format!("resume failed for session \"{id}\": Error: {error}")))
            }
        }
    }
}

/// The quit inspection's view of the spine Agents (`hasRunningTasks`).
impl crate::desktop_tasks::AgentRoster for DesktopSessions {
    fn list(&self) -> Result<Vec<crate::desktop_tasks::AgentView>, String> {
        self.agents
            .list()
            .into_iter()
            .filter_map(|listed| self.agents.get(&listed.id()))
            .map(|agent| {
                let inbox = agent.session().inbox()?;
                Ok(crate::desktop_tasks::AgentView {
                    id: WireText::from(agent.id().as_str()),
                    status: if agent.status() == AgentStatusKind::Running { "running" } else { "idle" }.into(),
                    delegation_depth: agent.header()["delegationDepth"].as_u64().unwrap_or(0),
                    next_turn: inbox.queue(InboxTarget::NextTurn).len() as u64,
                    next_step: inbox.queue(InboxTarget::NextStep).len() as u64,
                })
            })
            .collect()
    }
}

/// Several rosters as one (the spine's and `LiveAgents`').
pub struct Rosters(pub Vec<Arc<dyn crate::desktop_tasks::AgentRoster>>);

impl crate::desktop_tasks::AgentRoster for Rosters {
    fn list(&self) -> Result<Vec<crate::desktop_tasks::AgentView>, String> {
        let mut views = Vec::new();
        for roster in &self.0 {
            views.extend(roster.list()?);
        }
        Ok(views)
    }
}

fn agent_options(default: Option<ModelSelection>) -> AgentOptions {
    match default {
        Some(selection) => AgentOptions {
            provider: Some(selection.provider),
            model: Some(selection.model),
            reasoning_effort: selection.reasoning_effort,
            ..AgentOptions::default()
        },
        None => AgentOptions::default(),
    }
}

fn text(value: &WireText) -> String {
    String::from_utf16_lossy(&value.0)
}

/// A wire selection as the spine's [`ModelSelection`].
pub fn selection(choice: &T_ModelSelection) -> ModelSelection {
    ModelSelection {
        provider: text(&choice.f_provider),
        model: text(&choice.f_model),
        reasoning_effort: match &choice.f_reasoningEffort {
            MaybeMissing::Present(effort) => Some(text(effort)),
            MaybeMissing::Missing => None,
        },
    }
}

/// The desktop route's default selection as the spine's [`ModelSelection`].
pub fn default_selection(provider: &DeepSeekApiKeyProvider) -> Option<ModelSelection> {
    let config = provider.default_call_config()?;
    Some(ModelSelection {
        provider: text(&config.f_provider),
        model: text(&config.f_model),
        reasoning_effort: match &config.f_reasoningEffort {
            MaybeMissing::Present(effort) => Some(text(effort.value())),
            MaybeMissing::Missing => None,
        },
    })
}

fn call_config(selection: &ModelSelection) -> crate::wire_records::port_call_config_36dc490ab4d6::T_LlmCallConfig {
    use crate::wire_records::port_call_config_36dc490ab4d6::T_LlmCallConfig;
    T_LlmCallConfig {
        f_provider: WireText::from(selection.provider.as_str()).into(),
        f_model: WireText::from(selection.model.as_str()).into(),
        f_reasoningEffort: selection
            .reasoning_effort
            .as_deref()
            .map_or(MaybeMissing::Missing, |effort| MaybeMissing::Present(WireText::from(effort).into())),
        f_temperature: MaybeMissing::Missing,
        f_maxTokens: MaybeMissing::Missing,
        f_stop: MaybeMissing::Missing,
    }
}

#[cfg(test)]
#[path = "desktop_sessions_tests.rs"]
mod tests;
