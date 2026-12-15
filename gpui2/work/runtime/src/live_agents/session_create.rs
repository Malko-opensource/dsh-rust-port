//! Create or reuse owner Sessions and write model selection on the live log.
use super::{owner_prompt::PromptFailure, LiveAgent, LiveAgents};
use crate::{
    deepseek_messages::DeepSeekApiKeyProvider,
    desktop_tasks::AgentView,
    session_files::{Header, SessionReader, CURRENT},
    wire::{MaybeMissing, WireText},
    wire_records::port_types_bff8ad47a5fd::{
        T_ModelSelection, T_SessionCreateRequest, T_SessionCreateValue,
    },
    workspaces::{self, WorkspaceFile},
};
use uuid::Uuid;

impl LiveAgents {
    pub async fn create_owner_session(
        &self,
        store: &dyn SessionReader,
        workspace_file: Option<&WorkspaceFile>,
        request: T_SessionCreateRequest,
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
        let (workspace, canonical, cwd) = owner_location(workspace_file, request.f_workspaceId, explicit)?;
        let _activation = self.activation.lock().await;
        let existing = wanted
            .as_ref()
            .map(|id| store.workspace_file_session(id, false))
            .transpose()
            .map_err(failure)?
            .flatten()
            .map(|(header, _)| header);
        if let Some(header) = &existing {
            if header.origin.as_deref() == Some("subagent") {
                return Err(PromptFailure::busy("Session is owned by subagent routing"));
            }
            let previous = header
                .cwd
                .as_ref()
                .and_then(|cwd| workspaces::input_path(&cwd.0).ok())
                .and_then(|path| dunce::canonicalize(path).ok());
            if previous.as_ref() != Some(&canonical) {
                return Err(PromptFailure::new(
                    "session/conflict",
                    "The Session owns a different working directory",
                    None,
                ));
            }
            let belongs = workspace
                .as_ref()
                .is_none_or(|(_, view)| view.session_ids.contains(&header.id));
            let archived = workspace_file
                .map(|file| workspaces::session_is_archived(file, &header.id))
                .transpose()
                .map_err(failure)?
                .unwrap_or(false);
            if belongs && !archived {
                let agent = self
                    .activate_serialized(header)
                    .await
                    .map_err(PromptFailure::busy)?;
                let blank = !agent
                    .session
                    .as_ref()
                    .ok_or_else(|| PromptFailure::busy("Agent has no writable Session"))?
                    .has_started_turn()
                    .map_err(failure)?;
                if blank {
                    if preset.is_some() {
                        return Err(PromptFailure::new(
                            "agent-preset/conflict",
                            "The Session preset cannot be changed in this deployment",
                            None,
                        ));
                    }
                    return Ok(T_SessionCreateValue {
                        f_sessionId: header.id.clone().into(),
                        f_agentPreset: header
                            .agent_preset
                            .clone()
                            .map_or(MaybeMissing::Missing, MaybeMissing::Present),
                    });
                }
            }
        }

        let id = match (existing, wanted) {
            (None, Some(id)) => id,
            _ => WireText::from(format!("session-{}", Uuid::new_v4()).as_str()),
        };
        let header = Header {
            version: CURRENT,
            stored_version: CURRENT,
            id: id.clone(),
            created_at: chrono::Utc::now()
                .timestamp_millis()
                .try_into()
                .map_err(|_| failure("Session creation clock is negative".into()))?,
            cwd: Some(cwd),
            parent: None,
            seeded: false,
            origin: None,
            delegation_depth: 0,
            agent_preset: None,
        };
        let sessions = self
            .sessions
            .as_ref()
            .ok_or_else(|| PromptFailure::busy("Live Session storage is unavailable"))?;
        let writer = sessions
            .create(&header, None)
            .map_err(failure)?
            .ok_or_else(|| failure("Session could not be created".into()))?;
        if let Err(error) = writer.flush(None).await {
            let _ = sessions.dispose(&writer).await;
            return Err(failure(error));
        }
        if let Err(error) = self.enter(
            &id,
            AgentView {
                id: id.clone(),
                status: "idle".into(),
                delegation_depth: 0,
                next_turn: 0,
                next_step: 0,
            },
            None,
            Some(writer.clone()),
        ) {
            let _ = sessions.dispose(&writer).await;
            return Err(PromptFailure::busy(error));
        }
        if let Some((file, view)) = workspace {
            workspaces::attach_created_session(file, &view.workspace_id, &header).map_err(
                |error| {
                    PromptFailure::new(
                        "session/workspace-attach-failed",
                        error,
                        Some(String::from_utf16_lossy(&id.0)),
                    )
                },
            )?;
        }
        Ok(T_SessionCreateValue {
            f_sessionId: id.into(),
            f_agentPreset: MaybeMissing::Missing,
        })
    }
}

/// Where `session.create` places a Session: the named Workspace's path,
/// else the explicit `cwd`, else the Host's working directory, created and
/// canonicalized (shared by `LiveAgents` and the spine's desktop Sessions).
pub(crate) fn owner_location<'a>(
    workspace_file: Option<&'a WorkspaceFile>,
    workspace_id: MaybeMissing<crate::brands::port_types_381bc5a81bb4::T_WorkspaceId>,
    explicit: Option<WireText>,
) -> Result<(Option<(&'a WorkspaceFile, workspaces::View)>, std::path::PathBuf, WireText), PromptFailure> {
    let failure = |message: String| PromptFailure::new("gateway/internal", message, None);
        let workspace = match workspace_id {
            MaybeMissing::Missing => None,
            MaybeMissing::Present(value) => {
                if explicit.is_some() {
                    return Err(PromptFailure::new(
                        "gateway/bad-request",
                        "session.create accepts workspaceId or cwd, not both",
                        None,
                    ));
                }
                let id = String::from_utf16_lossy(&value.value().0);
                let file = workspace_file.ok_or_else(|| {
                    PromptFailure::new(
                        "workspace/not-found",
                        "Workspace registry is unavailable",
                        None,
                    )
                })?;
                let view = workspaces::list(file)
                    .map_err(failure)?
                    .into_iter()
                    .find(|workspace| workspace.workspace_id == id)
                    .ok_or_else(|| {
                        PromptFailure::new(
                            "workspace/not-found",
                            format!("workspace \"{id}\" not found"),
                            None,
                        )
                    })?;
                Some((file, view))
            }
        };
        let directory = workspace
            .as_ref()
            .map(|(_, view)| workspaces::input_path(&view.path))
            .or_else(|| {
                explicit
                    .as_ref()
                    .map(|path| workspaces::input_path(&path.0))
            })
            .unwrap_or_else(|| std::env::current_dir().map_err(|error| error.to_string()))
            .map_err(failure)?;
        let directory = if directory.is_absolute() {
            directory
        } else {
            std::env::current_dir()
                .map_err(|error| failure(error.to_string()))?
                .join(directory)
        };
        std::fs::create_dir_all(&directory).map_err(|error| failure(error.to_string()))?;
        let canonical =
            dunce::canonicalize(directory).map_err(|error| failure(error.to_string()))?;
        let cwd = WireText(workspaces::path_units(&canonical).map_err(failure)?);
    Ok((workspace, canonical, cwd))
}

impl LiveAgent {
    pub async fn select_owner_model(
        &self,
        provider: &DeepSeekApiKeyProvider,
        choice: &T_ModelSelection,
    ) -> Result<(), PromptFailure> {
        let _admission = self.prompt_admission.lock().await;
        provider.validate_selection(choice).map_err(|error| {
            PromptFailure::new("session/model-unavailable", error.message, Some(error.code))
        })?;
        let session = self
            .session
            .as_ref()
            .ok_or_else(|| PromptFailure::busy("Agent has no writable Session"))?;
        session.select_model(choice).map_err(PromptFailure::busy)?;
        self.output.committed(
            session
                .flush_with_cursor()
                .await
                .map_err(PromptFailure::busy)?,
        );
        if let Err(error) = provider.save_default_model(choice) {
            eprintln!("Unable to queue the profile default model selection: {error}");
        }
        Ok(())
    }
}
