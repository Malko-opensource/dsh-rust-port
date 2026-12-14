//! The tools' [`Terminals`] seam over the ported `terminals` service (`TerminalSessionService`).
use super::render::{ReadResult, SendResult, SessionSnapshot, SessionStatus, WaitReason};
use super::{Failure, ReadRequest, SendOperation, SendRequest, SpawnRequest, SpawnResult, Terminals};
use crate::plugin_host::registries::{AgentRef, Signal};
use crate::plugin_host::BoxFuture;
use crate::plugins::terminal as service;
use std::sync::Arc;

fn failure(error: service::TerminalError) -> Failure {
    let mut failure = Failure::new(error.name, error.message);
    failure.code = error.code;
    failure
}

fn status(status: service::SessionStatus) -> SessionStatus {
    match status {
        service::SessionStatus::Running => SessionStatus::Running,
        service::SessionStatus::Exited { exit_code, signal } => SessionStatus::Exited { exit_code, signal },
    }
}

fn snapshot(snapshot: service::SessionSnapshot) -> SessionSnapshot {
    SessionSnapshot {
        session_id: snapshot.session_id,
        name: snapshot.name,
        r#type: snapshot.r#type,
        pid: snapshot.pid,
        status: status(snapshot.status),
    }
}

fn send_result(result: service::SendResult) -> SendResult {
    SendResult {
        viewport: result.viewport,
        wait_reason: match result.wait_reason {
            service::WaitReason::StdinRead => WaitReason::StdinRead,
            service::WaitReason::InferredIdle => WaitReason::InferredIdle,
            service::WaitReason::Timeout => WaitReason::Timeout,
            service::WaitReason::SessionExit => WaitReason::SessionExit,
        },
        session_status: status(result.session_status),
        truncated: result.truncated,
    }
}

struct Operation(Arc<dyn service::SendOperation>);

impl SendOperation for Operation {
    fn done(&self) -> BoxFuture<'static, Result<SendResult, Failure>> {
        let done = self.0.done();
        Box::pin(async move { done.await.map(send_result).map_err(failure) })
    }

    fn read_output(&self) -> (String, bool) {
        self.0.read_output()
    }

    fn cancel(&self) -> bool {
        self.0.cancel()
    }
}

impl Terminals for service::TerminalSessionService {
    fn spawn(
        &self,
        owner: &AgentRef,
        request: SpawnRequest,
        signal: Signal,
    ) -> BoxFuture<'static, Result<SpawnResult, Failure>> {
        let me = self.arc();
        let owner = owner.clone();
        Box::pin(async move {
            let spawned = me
                .spawn(
                    &owner,
                    service::SpawnRequest {
                        r#type: request.r#type,
                        name: request.name,
                        cwd: Some(request.cwd),
                    },
                    Some(signal),
                )
                .await
                .map_err(failure)?;
            let motd = spawned.motd.clone().unwrap_or_default();
            Ok(SpawnResult {
                snapshot: snapshot(spawned),
                motd,
            })
        })
    }

    fn start_send(
        &self,
        owner: &AgentRef,
        id: &str,
        request: SendRequest,
    ) -> Result<Arc<dyn SendOperation>, Failure> {
        let operation = self
            .start_send(
                owner,
                id,
                service::SendRequest {
                    text: request.text,
                    submit: request.submit,
                    signal: request.signal,
                },
            )
            .map_err(failure)?;
        Ok(Arc::new(Operation(operation)))
    }

    fn read(&self, owner: &AgentRef, id: &str, request: ReadRequest) -> Result<ReadResult, Failure> {
        let result = service::TerminalSessionService::read(
            self,
            owner,
            id,
            service::ReadRequest {
                offset: request.offset,
                count: request.count,
            },
        )
        .map_err(failure)?;
        Ok(ReadResult {
            text: result.text,
            total_lines: result.total_lines as i64,
            line_begin: result.line_begin as i64,
            line_end: result.line_end as i64,
            truncated: result.truncated,
        })
    }

    fn signal(&self, owner: &AgentRef, id: &str, signal: &str) -> BoxFuture<'static, Result<i64, Failure>> {
        let signalled = service::TerminalSessionService::signal(self, owner, id, signal);
        Box::pin(async move { signalled.await.map_err(failure) })
    }

    fn kill(&self, owner: &AgentRef, id: &str) -> BoxFuture<'static, Result<bool, Failure>> {
        let me = self.arc();
        let owner = owner.clone();
        let id = id.to_string();
        Box::pin(async move { me.kill(&owner, &id, "model request").await.map_err(failure) })
    }

    fn list(&self, owner: &AgentRef) -> Vec<SessionSnapshot> {
        service::TerminalSessionService::list(self, owner)
            .into_iter()
            .map(snapshot)
            .collect()
    }
}
