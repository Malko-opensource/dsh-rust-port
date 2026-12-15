//! Live agent identity shared by job ownership, session disposal, and quit inspection.
use crate::{
    agent_inbox_driver::{self, ClaimedStep, StepAdmission, StepProgress},
    assistant_attempt::{AssistantAttempts, AssistantFrame, AssistantSettlement, AttemptFailure},
    deepseek_messages::{
        request_images, MessagesClient, MessagesCredential, MessagesRequest, MessagesRoute,
        ProviderFailure, RequestImages,
    },
    desktop_tasks::{AgentRoster, AgentView},
    local_jobs::{JobOwners, LiveJobOwner, Scope, SessionJobJournal},
    schedule_time::ScheduleInstant,
    session_inbox::{InboxMessage, InboxTarget},
    sqlite_sessions::{BufferedSessionEvents, LiveSqliteSessions, SessionEventInput},
    step_request::{RequestState, ResolvedStepRequest},
    wire::{MaybeMissing, WireText},
};
use indexmap::IndexMap;
mod owner_prompt;
pub use owner_prompt::{OwnerPrompt, OwnerPromptPart, QueueAction};
mod uploaded_files;
mod session_output;
mod session_create;
pub(crate) mod tools;
pub use session_output::SessionOutput;
pub use uploaded_files::EncodedUpload;
pub use uploaded_files::UploadValue;
pub use owner_prompt::PromptFailure;
pub(crate) use owner_prompt::Admission;
pub use uploaded_files::StagedAttachment;
pub(crate) use uploaded_files::{admit_file, admit_stream, StagedFiles};
pub(crate) use session_create::owner_location;
use std::{collections::HashMap, sync::{Arc, Mutex, Weak}};
use tokio::sync::watch;

pub struct LiveAgent {
    view: Mutex<AgentView>,
    jobs: Arc<LiveJobOwner>,
    session: Option<Arc<BufferedSessionEvents>>,
    original_directory: Option<WireText>,
    activity_changed: watch::Sender<()>,
    assistant_attempts: AssistantAttempts,
    request_state: tokio::sync::Mutex<RequestState>,
    inbox_driver: tokio::sync::Mutex<()>,
    output: Arc<SessionOutput>,
    owner_drive: Mutex<owner_prompt::OwnerDrive>,
    prompt_admission: tokio::sync::Mutex<()>,
    uploads: Mutex<uploaded_files::StagedFiles>,
}

/// Dependencies captured by the owner after it admits one step.
pub(crate) struct DeepSeekStep<'a> {
    pub position: (u64, u64),
    pub resolved: ResolvedStepRequest<'a>,
    pub route: &'a MessagesRoute<'a>,
    pub client: &'a MessagesClient,
    pub retry_policy: Option<&'a crate::llm_retry::Policy>,
    pub attachments: Option<&'a crate::attachment_store::LocalAttachments>,
    pub image_settings: Option<(request_images::TargetPolicy, request_images::Budget)>,
    pub image_offload: bool,
    pub runtime_context: crate::runtime_context::Context<'a>,
    pub user_id: &'a str,
    pub additional_headers: reqwest::header::HeaderMap,
    pub cancellation: Option<watch::Receiver<bool>>,
}

pub struct QueuedReminder {
    session: Arc<BufferedSessionEvents>,
    message_id: WireText,
}

pub struct AcknowledgedReminder {
    pub(crate) session_id: WireText,
    pub(crate) message_id: WireText,
    pub(crate) delivered_at: ScheduleInstant,
}

impl QueuedReminder {
    pub(crate) fn enqueue(
        session: Arc<BufferedSessionEvents>,
        text: &WireText,
    ) -> Result<Self, String> {
        let message = InboxMessage::schedule_reminder(text)?;
        let message_id = message.id().clone();
        session.append_inbox(InboxTarget::NextTurn, message)?;
        Ok(Self {
            session,
            message_id,
        })
    }

    pub fn message_id(&self) -> &WireText {
        &self.message_id
    }

    pub async fn flush(self) -> Result<AcknowledgedReminder, String> {
        self.session.flush(None).await?;
        let delivered_at =
            ScheduleInstant::from_epoch_millis(chrono::Utc::now().timestamp_millis())
                .ok_or("Schedule delivery clock is outside the durable date range")?;
        Ok(AcknowledgedReminder {
            session_id: self.session.id().clone(),
            message_id: self.message_id,
            delivered_at,
        })
    }
}

struct InboxActivity<'a>(&'a LiveAgent);

impl Drop for InboxActivity<'_> {
    fn drop(&mut self) {
        self.0.set_execution_status("idle");
    }
}

async fn wait_for_stop(signal: Option<&mut watch::Receiver<bool>>) {
    if let Some(signal) = signal {
        if signal.wait_for(|stopped| *stopped).await.is_ok() {
            return;
        }
    }
    std::future::pending::<()>().await;
}

impl LiveAgent {
    pub fn update(&self, view: AgentView) -> Result<(), String> {
        if &view.id != self.jobs.id() {
            return Err("Agent update refers to another Session".into());
        }
        let mut current = self.view.lock().unwrap();
        let changed = current.status != view.status
            || current.next_turn != view.next_turn
            || current.next_step != view.next_step;
        *current = view;
        drop(current);
        if changed {
            self.activity_changed.send_replace(());
        }
        Ok(())
    }

    fn set_execution_status(&self, status: &str) {
        let mut view = self.view.lock().unwrap();
        if view.status != status {
            view.status = status.into();
            drop(view);
            self.output.set_running(status == "running");
            self.activity_changed.send_replace(());
            if let Some(signals) = self.signals() {
                signals.publish(crate::session_events::SessionSignal::Status {
                    id: self.jobs.id().clone(),
                    running: status == "running",
                });
            }
        }
    }

    fn signals(&self) -> Option<&Arc<crate::session_events::SessionSignals>> {
        self.session.as_ref().and_then(|session| session.signals())
    }

    /// `agent/assistant-stream`: fold and deliver one frame with the live cursor it was observed at.
    fn publish_assistant(&self, frame: &AssistantFrame) {
        if let (Some(session), Some(signals)) = (self.session.as_ref(), self.signals()) {
            if let Ok(cursor) = session.live_cursor() {
                signals.publish_assistant(session.id(), frame, cursor);
            }
        }
    }

    /// `agent/error` with the failure's rendered chain.
    pub(crate) fn publish_error(&self, message: String) {
        if let Some(signals) = self.signals() {
            signals.publish(crate::session_events::SessionSignal::Error {
                id: self.jobs.id().clone(),
                message,
            });
        }
    }

    pub fn queue_input(&self, target: InboxTarget, message: InboxMessage) -> Result<(), String> {
        self.session
            .as_ref()
            .ok_or("Agent has no writable Session inbox")?
            .append_inbox(target, message)?;
        self.activity_changed.send_replace(());
        Ok(())
    }

    /// Own consecutive queued turns. The step callback runs the resolved native
    /// request and settles its tool results before returning step progress.
    pub async fn drive_inbox<Prepare, Preparation, Run, Execution>(
        &self,
        cancellation: Option<watch::Receiver<bool>>,
        prepare: Prepare,
        run: Run,
    ) -> Result<(), AttemptFailure>
    where
        Prepare: FnMut(ClaimedStep) -> Preparation,
        Preparation: std::future::Future<Output = Result<StepAdmission, AttemptFailure>>,
        Run: FnMut(u64, u64) -> Execution,
        Execution: std::future::Future<Output = Result<StepProgress, AttemptFailure>>,
    {
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| AttemptFailure::Settlement("Agent has no writable Session".into()))?;
        let _driver = self.inbox_driver.lock().await;
        self.set_execution_status("running");
        let _activity = InboxActivity(self);
        agent_inbox_driver::drive(
            session,
            self.assistant_attempts.shutdown_signal(),
            cancellation,
            prepare,
            run,
        )
        .await
    }

    pub fn request_history(
        &self,
        mode: crate::request_history::ToolUpdateMode,
    ) -> Result<crate::request_history::RequestHistory, String> {
        self.session
            .as_ref()
            .ok_or("Agent has no writable Session")?
            .request_history(mode)
    }

    /// Record and execute the resolved request for the current Session step.
    pub(crate) async fn run_deepseek_step(
        &self,
        step: DeepSeekStep<'_>,
        credential: impl Fn() -> Result<MessagesCredential, ProviderFailure>,
        mut access: impl FnMut(&serde_json::value::RawValue) -> Option<WireText>,
        mut on_replay_degrade: impl FnMut(&str),
        mut emit: impl FnMut(AssistantFrame),
    ) -> Result<AssistantSettlement, AttemptFailure> {
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| AttemptFailure::Settlement("Agent has no writable Session".into()))?;
        let mut request_state = self
            .request_state
            .try_lock()
            .map_err(|_| AttemptFailure::Settlement("An Agent request is already active".into()))?;
        if self.assistant_attempts.is_stopping()
            || step
                .cancellation
                .as_ref()
                .is_some_and(|signal| *signal.borrow())
        {
            return Err(AttemptFailure::Provider(ProviderFailure::new(
                "ABORTED",
                "Assistant request stopped",
            )));
        }
        if step.resolved.system_updates_in_history != step.route.system_updates_in_history {
            return Err(AttemptFailure::Settlement(
                "Resolved model system-update policy disagrees with the request route".into(),
            ));
        }
        let decode = |text: &WireText| {
            String::from_utf16(&text.0)
                .map_err(|_| AttemptFailure::Settlement("Invalid model request identity".into()))
        };
        let model = decode(&step.resolved.config.f_model)?;
        let session_id = decode(session.id())?;
        let effort = match &step.resolved.config.f_reasoningEffort {
            MaybeMissing::Missing => None,
            MaybeMissing::Present(value) => Some(decode(value.value())?),
        };
        let mut shutdown = self.assistant_attempts.shutdown_signal();
        let mut caller = step.cancellation.clone();
        let cancelled = || AttemptFailure::Provider(ProviderFailure::new("ABORTED", "Assistant request stopped"));
        let mut chain = crate::llm_retry::Chain::default();
        let provider = &step.resolved.config.f_provider;
        let (turn, substep) = step.position;
        loop {
            if *shutdown.borrow() || caller.as_ref().is_some_and(|signal| *signal.borrow()) {
                return Err(cancelled());
            }
            let history = session.record_step_request(&mut request_state, step.position, &step.resolved, step.runtime_context)
                .map_err(AttemptFailure::Settlement)?;
            let options = step.resolved.generation_options(&model, effort.as_deref())
                .map_err(AttemptFailure::Settlement)?;
            let prepared = match step.image_settings {
                Some((policy, budget)) => {
                    tokio::select! {
                        biased;
                        _ = wait_for_stop(Some(&mut shutdown)) => return Err(cancelled()),
                        _ = wait_for_stop(caller.as_mut()) => return Err(cancelled()),
                        result = request_images::prepare(history.messages(), step.attachments, policy, budget) => result.map(Some),
                    }
                }
                None => Ok(None),
            };
            let stream = prepared.and_then(|prepared| {
                let images = prepared.as_ref().map_or_else(
                    || RequestImages { text_only: true, ..RequestImages::default() },
                    request_images::PreparedImages::for_wire,
                );
                let payload = history.prepare(options, step.route, &images, &mut access, &mut on_replay_degrade)?;
                step.client.stream(
                    MessagesRequest {
                        session_id: Some(&session_id),
                        user_id: step.user_id,
                        payload: &payload,
                        compaction: false,
                        additional_headers: step.additional_headers.clone(),
                    },
                    credential()?,
                    step.cancellation.clone(),
                )
            });
            let failure = match stream {
                Ok(stream) => {
                    self.output.committed(session.flush_with_cursor().await.map_err(AttemptFailure::Settlement)?);
                    match self.assistant_attempts.run(session, turn, substep, provider, stream, |frame| {
                        self.output.accept(&frame);
                        self.publish_assistant(&frame);
                        emit(frame);
                    }).await {
                        Ok(settlement) => return Ok(settlement),
                        Err(AttemptFailure::Provider(failure)) => failure,
                        Err(error) => return Err(error),
                    }
                }
                Err(failure) => {
                    self.assistant_attempts.reject_before_transport(session, step.position, failure.clone(), |frame| {
                        self.output.accept(&frame);
                        self.publish_assistant(&frame);
                        emit(frame);
                    }).await?;
                    failure
                }
            };
            let stopping = || *shutdown.borrow() || caller.as_ref().is_some_and(|signal| *signal.borrow());
            if stopping() {
                return Err(cancelled());
            }
            let mut planned = None;
            if let Some(policy) = step.retry_policy.filter(|policy| !policy.always()) {
                planned = chain.schedule(policy, provider, step.position, &failure)
                    .map_err(AttemptFailure::Settlement)?;
            }
            if planned.is_none() && step.image_offload && failure.code == request_images::IMAGE_OFFLOAD_REQUIRED {
                if let Some(count) = failure.offload_images.filter(|&count| count > 0) {
                    if session.offload_step_images(step.position, request_state.surface_generation, count, stopping)
                        .map_err(AttemptFailure::Settlement)?
                    {
                        self.output.committed(session.flush_with_cursor().await.map_err(AttemptFailure::Settlement)?);
                        continue;
                    }
                }
            }
            if let Some(policy) = step.retry_policy.filter(|policy| policy.always()) {
                planned = chain.schedule(policy, provider, step.position, &failure)
                    .map_err(AttemptFailure::Settlement)?;
            }
            if stopping() {
                return Err(cancelled());
            }
            let Some((record, start, delay)) = planned else {
                return Err(AttemptFailure::Provider(failure));
            };
            session.append(vec![record]).map_err(AttemptFailure::Settlement)?;
            self.output.committed(session.flush_with_cursor().await.map_err(AttemptFailure::Settlement)?);
            tokio::select! {
                biased;
                _ = wait_for_stop(Some(&mut shutdown)) => return Err(cancelled()),
                _ = wait_for_stop(caller.as_mut()) => return Err(cancelled()),
                _ = tokio::time::sleep(delay) => {}
            }
            if *shutdown.borrow() || caller.as_ref().is_some_and(|signal| *signal.borrow()) {
                return Err(cancelled());
            }
            let started = SessionEventInput::from_payload("llm/retry-started".into(), &start)
                .map_err(AttemptFailure::Settlement)?;
            session.append(vec![started]).map_err(AttemptFailure::Settlement)?;
            self.output.committed(session.flush_with_cursor().await.map_err(AttemptFailure::Settlement)?);
        }
    }

    pub fn queue_schedule_reminder(&self, text: &WireText) -> Result<QueuedReminder, String> {
        let session = self
            .session
            .as_ref()
            .ok_or("Agent has no writable Session inbox")?;
        QueuedReminder::enqueue(session.clone(), text)
    }

    pub async fn flush_inbox(&self) -> Result<(), String> {
        self.session
            .as_ref()
            .ok_or("Agent has no writable Session inbox")?
            .flush(None)
            .await
    }

    pub(crate) fn has_reminder(&self, id: &WireText) -> Result<bool, String> {
        let Some(session) = &self.session else {
            return Ok(false);
        };
        let inbox = session.inbox()?;
        Ok([InboxTarget::NextTurn, InboxTarget::NextStep]
            .into_iter()
            .any(|target| inbox.queue(target).iter().any(|message| message.id() == id)))
    }

    pub(crate) fn is_idle(&self) -> bool {
        self.view.lock().unwrap().status == "idle"
    }

    pub(crate) fn name_if_untitled(&self, title: WireText) -> Result<(), String> {
        self.session
            .as_ref()
            .map_or(Ok(()), |session| session.name_if_untitled(title))
    }
}

#[derive(Default)]
struct State {
    closing: bool,
    agents: IndexMap<WireText, Arc<LiveAgent>>,
    outputs: HashMap<WireText, Weak<SessionOutput>>,
}

fn session_output(outputs: &mut HashMap<WireText, Weak<SessionOutput>>, id: &WireText) -> Arc<SessionOutput> {
    if let Some(output) = outputs.get(id).and_then(Weak::upgrade) {
        return output;
    }
    outputs.retain(|_, observer| observer.strong_count() != 0);
    let output = Arc::new(SessionOutput::default());
    outputs.insert(id.clone(), Arc::downgrade(&output));
    output
}

pub struct LiveAgents {
    activation: tokio::sync::Mutex<()>,
    state: Mutex<State>,
    sessions: Option<Arc<LiveSqliteSessions>>,
    activity_changed: watch::Sender<()>,
}

impl LiveAgents {
    pub fn new(sessions: Option<Arc<LiveSqliteSessions>>) -> Self {
        Self {
            activation: tokio::sync::Mutex::new(()),
            state: Mutex::default(),
            sessions,
            activity_changed: watch::channel(()).0,
        }
    }

    fn signals(&self) -> Option<&Arc<crate::session_events::SessionSignals>> {
        self.sessions.as_ref().and_then(|sessions| sessions.signals())
    }

    pub(crate) fn delegation_depth(&self, id: &WireText) -> Option<u64> {
        let agent = self.state.lock().unwrap().agents.get(id).cloned()?;
        let depth = agent.view.lock().unwrap().delegation_depth;
        Some(depth)
    }

    pub fn observe_output(&self, session: &WireText) -> Arc<SessionOutput> {
        let mut state = self.state.lock().unwrap();
        let output = session_output(&mut state.outputs, session);
        if state.closing {
            output.close();
        }
        output
    }

    pub fn cancel_owner(&self, id: &WireText) -> bool {
        let Some(agent) = self.schedule_agent(id) else { return false; };
        agent.owner_drive.lock().unwrap().cancel();
        true
    }

    pub(crate) fn schedule_agent(&self, id: &WireText) -> Option<Arc<LiveAgent>> {
        let state = self.state.lock().unwrap();
        if state.closing {
            return None;
        }
        state.agents.get(id).cloned()
    }

    pub(crate) fn subscribe_activity(&self) -> watch::Receiver<()> {
        self.activity_changed.subscribe()
    }

    pub fn enter(
        &self,
        session_id: &WireText,
        view: AgentView,
        scope: Option<Scope>,
        session: Option<Arc<BufferedSessionEvents>>,
    ) -> Result<Arc<LiveAgent>, String> {
        self.enter_with_directory(session_id, view, scope, session, None)
    }

    fn enter_with_directory(
        &self,
        session_id: &WireText,
        view: AgentView,
        scope: Option<Scope>,
        session: Option<Arc<BufferedSessionEvents>>,
        original_directory: Option<WireText>,
    ) -> Result<Arc<LiveAgent>, String> {
        if &view.id != session_id
            || session
                .as_ref()
                .is_some_and(|writer| writer.id() != session_id)
        {
            return Err("Agent id does not match Session id".into());
        }
        if let Some(writer) = &session {
            if !self
                .sessions
                .as_ref()
                .is_some_and(|store| store.owns(writer))
            {
                return Err("Agent Session writer belongs to another live store".into());
            }
        }
        let request_state = session
            .as_ref()
            .map(|session| session.request_state())
            .transpose()?
            .unwrap_or_default();
        let mut state = self.state.lock().unwrap();
        if state.closing {
            return Err("Agent registry is closing".into());
        }
        if state.agents.contains_key(session_id) {
            return Err("Agent is already registered for this Session".into());
        }
        let journal = session
            .clone()
            .map(|writer| writer as Arc<dyn SessionJobJournal>);
        let agent = Arc::new(LiveAgent {
            view: Mutex::new(view),
            jobs: Arc::new(LiveJobOwner::new(session_id.clone(), scope, journal)),
            session,
            original_directory,
            activity_changed: self.activity_changed.clone(),
            assistant_attempts: AssistantAttempts::default(),
            request_state: tokio::sync::Mutex::new(request_state),
            inbox_driver: tokio::sync::Mutex::new(()),
            output: session_output(&mut state.outputs, session_id),
            owner_drive: Mutex::default(),
            prompt_admission: tokio::sync::Mutex::new(()),
            uploads: Mutex::default(),
        });
        state.agents.insert(session_id.clone(), agent.clone());
        self.activity_changed.send_replace(());
        drop(state);
        if let Some(signals) = self.signals() {
            // `summaryFor(agent.session)` is read now, as the original's
            // synchronous listener does; a new Agent is not running yet.
            let session = self.sessions.as_ref().and_then(|sessions| {
                sessions.agent_session(&session_id, agent.session.as_ref(), Some(false))
            });
            signals.publish(crate::session_events::SessionSignal::AgentCreated { id: session_id.clone(), session });
        }
        Ok(agent)
    }

    pub async fn detach(&self, agent: &Arc<LiveAgent>) -> Result<(), String> {
        let _activation = self.activation.lock().await;
        self.detach_serialized(agent).await
    }

    async fn detach_serialized(&self, agent: &Arc<LiveAgent>) -> Result<(), String> {
        let key = agent.jobs.id();
        let is_current = |state: &State| {
            state
                .agents
                .get(key)
                .is_some_and(|entry| Arc::ptr_eq(entry, agent))
        };
        if !is_current(&self.state.lock().unwrap()) {
            return Ok(());
        }
        agent.assistant_attempts.stop().await;
        drop(agent.inbox_driver.lock().await);
        drop(agent.request_state.lock().await);
        agent.jobs.dispose().await;
        // The original's order: close the stored handle, detach the Agent
        // (`agent/disposed` still sees the registered Session, with the Agent
        // gone), then detach the Session (`session/disposed`).
        let result = match (self.sessions.as_ref(), agent.session.as_ref()) {
            (Some(sessions), Some(session)) => sessions.close_writer(session).await,
            _ => Ok(()),
        };
        let mut state = self.state.lock().unwrap();
        if is_current(&state) {
            state.agents.shift_remove(key);
            self.activity_changed.send_replace(());
            drop(state);
            if let Some(signals) = self.signals() {
                let session = self
                    .sessions
                    .as_ref()
                    .and_then(|sessions| sessions.agent_session(key, agent.session.as_ref(), None));
                signals.publish(crate::session_events::SessionSignal::AgentDisposed { id: key.clone(), session });
            }
        } else {
            drop(state);
        }
        if let (Some(sessions), Some(session)) = (self.sessions.as_ref(), agent.session.as_ref()) {
            sessions.release(session);
        }
        result
    }

    pub async fn close(&self) -> Result<(), String> {
        let _activation = self.activation.lock().await;
        let agents = {
            let mut state = self.state.lock().unwrap();
            state.closing = true;
            for output in state.outputs.values().filter_map(Weak::upgrade) {
                output.close();
            }
            state.agents.values().cloned().collect::<Vec<_>>()
        };
        let mut failures = Vec::new();
        for agent in agents {
            if let Err(error) = self.detach_serialized(&agent).await {
                failures.push(error);
            }
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(failures.join("\n"))
        }
    }
}

impl JobOwners for LiveAgents {
    fn get(&self, session: &WireText) -> Option<Arc<LiveJobOwner>> {
        self.state
            .lock()
            .unwrap()
            .agents
            .get(session)
            .map(|agent| agent.jobs.clone())
    }
}

impl AgentRoster for LiveAgents {
    fn list(&self) -> Result<Vec<AgentView>, String> {
        let agents = self
            .state
            .lock()
            .unwrap()
            .agents
            .values()
            .cloned()
            .collect::<Vec<_>>();
        agents
            .iter()
            .map(|agent| {
                let mut view = agent.view.lock().unwrap().clone();
                if let Some(session) = &agent.session {
                    let inbox = session.inbox()?;
                    view.next_turn = inbox.queue(InboxTarget::NextTurn).len() as u64;
                    view.next_step = inbox.queue(InboxTarget::NextStep).len() as u64;
                }
                Ok(view)
            })
            .collect()
    }
}
