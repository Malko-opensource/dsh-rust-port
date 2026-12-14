//! `apply_patch` execution (packages/fs/tool-fs/src/patch/{plan,preflight,
//! execute}.ts) and its tool value, rendering and presentation meta
//! (`apply-patch-output.ts`). Parsing and hunk application reuse the
//! existing `crate::fs_patch` port of `@deepseek-ai/dsh-fs-patch`.
use super::diff::compute_hunk_diffs;
use crate::wire_records::port_types_8472331fd03d::N_18_T_HunkApplyFailure_f_stage as Stage;
use super::sandbox::{remediate_fs_error, FsSandboxController};
use super::schema::ToolFailure;
use super::service::*;
use super::tool_fs::{actor, ensure_cwd, Env, OffFs};
use crate::fs_patch::{self, PatchHunk, PatchOperation};
use crate::plugin_host::registries::tools::ToolInvocation;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::Arc;

/// `PatchOperationRecord`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub index: usize,
    pub kind: &'static str,
    pub path: String,
    pub destination: Option<String>,
    pub patch_line: u64,
}

/// `PatchFileChange`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: String,
    pub before: Option<String>,
    pub after: Option<String>,
}

/// `PatchFailure`; `code` is an `FsErrorCode` string or a patch code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Failure {
    pub code: String,
    pub message: String,
    pub hunk_line: Option<u64>,
}

/// `PatchRefusal`.
#[derive(Clone, Debug)]
pub struct Refusal {
    pub operation: Record,
    pub failure: Failure,
}

/// `PatchOperationOutcome`.
#[derive(Clone, Debug)]
pub enum Outcome {
    Completed(Record, Vec<Change>),
    Failed(Record, Failure, Vec<Change>),
    Unknown(Record, Failure),
    Skipped(Record),
}

/// `PatchExecutionReport`.
#[derive(Clone, Debug)]
pub enum Report {
    Syntax(Failure),
    Preflight(Vec<Refusal>),
    Commit {
        outcomes: Vec<Outcome>,
        affected_paths: Vec<String>,
        cancelled: bool,
    },
}

enum Effect {
    Add(String),
    // Shared, so a provider job can own them (`PatchHunk` is not `Clone`).
    Update(Arc<Vec<PatchHunk>>),
    Delete,
    Move(FsTarget, Arc<Vec<PatchHunk>>),
}

struct Planned {
    record: Record,
    target: FsTarget,
    raw_path: String,
    effect: Effect,
}

fn text(units: &crate::wire::WireText) -> String {
    String::from_utf16_lossy(&units.0)
}

/// `patchFailure(sandbox, policy, error, path)`.
fn patch_failure(sandbox: &FsSandboxController, policy: Option<&SandboxExecutionPolicy>, error: FsError, path: &str) -> Failure {
    let mapped = remediate_fs_error(sandbox.map_error(error, policy), path);
    Failure {
        code: mapped.code.as_str().to_owned(),
        message: mapped.message,
        hunk_line: None,
    }
}

struct Run<'a> {
    env: &'a Env,
    fs: &'a OffFs,
    sandbox: &'a FsSandboxController,
    call: &'a ToolInvocation,
    policy: Option<&'a SandboxExecutionPolicy>,
}

impl Run<'_> {
    fn signal(&self) -> Option<&crate::plugin_host::registries::Signal> {
        Some(&self.call.signal)
    }

    async fn source_intent(&self, target: &FsTarget, delete: bool) -> Result<Option<FsVersion>, FsError> {
        if delete {
            delete_intent(&self.env.ctx, target, &actor(self.call)).await
        } else {
            edit_intent(&self.env.ctx, target, &actor(self.call)).await
        }
    }

    async fn destination_intent(&self, target: &FsTarget) -> Result<Option<FsWriteIntent>, FsError> {
        write_intent(&self.env.ctx, target, &actor(self.call), None).await
    }

    /// `resolve(path)` in `planPatch`: the session directory is awaited on
    /// the host before each provider call, as the original awaits
    /// `sessionResolveOptions` per path.
    async fn resolve(&self, targets: &mut HashMap<String, FsTarget>, path: &str) -> Result<FsTarget, FsError> {
        let cwd = ensure_cwd(&self.env.ctx, self.call).await?;
        let target = self.fs.resolve(path, Some(&cwd), self.signal()).await?;
        if let Some(prior) = targets.get(&target.target_key) {
            return Ok(prior.clone());
        }
        targets.insert(target.target_key.clone(), target.clone());
        Ok(target)
    }

    /// `planPatch`.
    async fn plan(&self, parsed: Vec<PatchOperation>) -> Result<(Vec<Planned>, Vec<Refusal>), ToolFailure> {
        let mut targets: HashMap<String, FsTarget> = HashMap::new();
        let mut operations = Vec::new();
        let mut refusals = Vec::new();
        for (index, operation) in parsed.into_iter().enumerate() {
            let (kind, path, line, move_to, effect_src) = match operation {
                PatchOperation::V0(add) => ("add", text(&add.f_path), add.f_lineNumber.get(), None, Some(Err(text(&add.f_content)))),
                PatchOperation::V1(delete) => ("delete", text(&delete.f_path), delete.f_lineNumber.get(), None, None),
                PatchOperation::V2(update) => {
                    let move_to = match &update.f_moveTo {
                        crate::wire::MaybeMissing::Present(to) => Some(text(to)),
                        _ => None,
                    };
                    (
                        if move_to.is_some() { "move" } else { "update" },
                        text(&update.f_path),
                        update.f_lineNumber.get(),
                        move_to,
                        Some(Ok(Arc::new(update.f_hunks))),
                    )
                }
            };
            let mut record = Record {
                index,
                kind,
                path: path.clone(),
                destination: move_to.clone(),
                patch_line: line as u64,
            };
            let mut failure_path = path.clone();
            let result: Result<Planned, FsError> = async {
                let target = self.resolve(&mut targets, &path).await?;
                record.path = target.display_path.clone();
                let effect = match (kind, effect_src) {
                    ("add", Some(Err(content))) => Effect::Add(content),
                    ("delete", _) => Effect::Delete,
                    ("update", Some(Ok(hunks))) => Effect::Update(hunks),
                    (_, Some(Ok(hunks))) => {
                        let to = move_to.clone().unwrap_or_default();
                        failure_path = to.clone();
                        let destination = self.resolve(&mut targets, &to).await?;
                        record.destination = Some(destination.display_path.clone());
                        Effect::Move(destination, hunks)
                    }
                    _ => unreachable!("closed parsed-operation union"),
                };
                Ok::<Planned, FsError>(Planned {
                    record: record.clone(),
                    target,
                    raw_path: path.clone(),
                    effect,
                })
            }
            .await;
            match result {
                Ok(planned) => operations.push(planned),
                // `if (!(error instanceof FsError)) throw error`
                Err(error) if error.foreign.is_some() => return Err(error.into()),
                Err(error) => refusals.push(Refusal {
                    operation: record,
                    failure: patch_failure(self.sandbox, self.policy, error, &failure_path),
                }),
            }
        }
        Ok((operations, refusals))
    }
}

#[derive(Clone)]
struct Simulated {
    exists: bool,
    info: Option<FsInfo>,
    content: Option<String>,
    touched: bool,
}

/// `Preflight`.
struct Preflight<'a, 'b> {
    run: &'a Run<'b>,
    failure_path: String,
    states: HashMap<String, Simulated>,
}

impl Preflight<'_, '_> {
    async fn state(&mut self, target: &FsTarget) -> Result<Simulated, FsError> {
        if let Some(known) = self.states.get(&target.target_key) {
            return Ok(known.clone());
        }
        let info = self.run.fs.stat(target, self.run.signal()).await?;
        let state = Simulated {
            exists: info.is_some(),
            info,
            content: None,
            touched: false,
        };
        self.states.insert(target.target_key.clone(), state.clone());
        Ok(state)
    }

    fn regular(state: &Simulated, target: &FsTarget) -> Result<(), FsError> {
        if state.info.as_ref().is_some_and(|info| info.file_type != FileType::File) {
            return Err(FsError::new(
                format!("cannot modify \"{}\": not a regular file", target.display_path),
                FsErrorCode::NotRegularFile,
            ));
        }
        Ok(())
    }

    async fn source(&self, state: &Simulated, target: &FsTarget, kind: &str) -> Result<(), FsError> {
        let intent = if state.touched {
            None
        } else {
            self.run.source_intent(target, kind == "delete").await?
        };
        if !state.exists {
            return Err(FsError::new(
                format!("cannot {kind} \"{}\": not found", target.display_path),
                FsErrorCode::NotFound,
            ));
        }
        Self::regular(state, target)?;
        if let Some(version) = intent {
            if Some(&version) != state.info.as_ref().map(|info| &info.version) {
                return Err(FsError::new(
                    format!("cannot {kind} \"{}\": file changed since it was read", target.display_path),
                    FsErrorCode::StaleVersion,
                ));
            }
        }
        Ok(())
    }

    async fn destination(&self, state: &Simulated, target: &FsTarget) -> Result<(), FsError> {
        let intent = if state.touched {
            None
        } else {
            self.run.destination_intent(target).await?
        };
        Self::regular(state, target)?;
        match intent {
            Some(FsWriteIntent::CreateIfAbsent) if state.exists => Err(FsError::new(
                format!("cannot overwrite existing \"{}\" without reading it first", target.display_path),
                FsErrorCode::NotObserved,
            )),
            Some(FsWriteIntent::ReplaceIfVersion(version))
                if !state.exists || state.info.as_ref().map(|info| &info.version) != Some(&version) =>
            {
                Err(FsError::new(
                    format!("cannot write \"{}\": file changed since it was read", target.display_path),
                    FsErrorCode::StaleVersion,
                ))
            }
            _ => Ok(()),
        }
    }

    async fn content(&mut self, target: &FsTarget) -> Result<String, FsError> {
        let state = self.states.get(&target.target_key).cloned();
        if let Some(content) = state.as_ref().and_then(|s| s.content.clone()) {
            return Ok(content);
        }
        let text = self.run.fs.read_text(target, self.run.signal()).await?;
        if text.contains('\0') {
            return Err(FsError::new(
                format!("cannot patch \"{}\": binary file", target.display_path),
                FsErrorCode::NotText,
            ));
        }
        let content = text.replace("\r\n", "\n");
        if let Some(entry) = self.states.get_mut(&target.target_key) {
            entry.content = Some(content.clone());
        }
        Ok(content)
    }

    fn publish(&mut self, target: &FsTarget, content: Option<String>) {
        self.states.insert(
            target.target_key.clone(),
            Simulated {
                exists: content.is_some(),
                info: None,
                content,
                touched: true,
            },
        );
    }

    async fn check(&mut self, operation: &Planned) -> Result<Option<Failure>, ToolFailure> {
        self.failure_path = operation.target.display_path.clone();
        match self.simulate(operation).await {
            Ok(failure) => Ok(failure),
            Err(error) if error.foreign.is_some() => Err(error.into()),
            Err(error) => Ok(Some(patch_failure(self.run.sandbox, self.run.policy, error, &self.failure_path.clone()))),
        }
    }

    async fn simulate(&mut self, operation: &Planned) -> Result<Option<Failure>, FsError> {
        let target = &operation.target;
        if let Effect::Move(destination, _) = &operation.effect {
            if destination.target_key == target.target_key {
                return Err(FsError::new(
                    format!("cannot move \"{}\" to itself", target.display_path),
                    FsErrorCode::SameTarget,
                ));
            }
        }
        if matches!(operation.effect, Effect::Delete | Effect::Move(..)) {
            let cwd = ensure_cwd(&self.run.env.ctx, self.run.call).await?;
            let info = self.run.fs.lstat(&operation.raw_path, Some(&cwd), None).await?;
            if info.is_some_and(|info| info.path_type == PathType::Symlink) {
                return Ok(Some(Failure {
                    code: "PATCH_SYMLINK_SOURCE".into(),
                    message: format!(
                        "cannot {} \"{}\": path is a symbolic link — operate on its target path instead",
                        operation.record.kind, target.display_path
                    ),
                    hunk_line: None,
                }));
            }
        }
        let state = self.state(target).await?;
        match &operation.effect {
            Effect::Add(content) => {
                self.destination(&state, target).await?;
                self.publish(target, Some(content.clone()));
                Ok(None)
            }
            Effect::Delete => {
                self.source(&state, target, "delete").await?;
                self.publish(target, None);
                Ok(None)
            }
            Effect::Update(hunks) | Effect::Move(_, hunks) => {
                let moving = matches!(operation.effect, Effect::Move(..));
                self.source(&state, target, if moving { "move" } else { "edit" }).await?;
                if let Effect::Move(destination, _) = &operation.effect {
                    self.failure_path = destination.display_path.clone();
                    let destination_state = self.state(destination).await?;
                    self.destination(&destination_state, destination).await?;
                    self.failure_path = target.display_path.clone();
                }
                let before = self.content(target).await?;
                let units: Vec<u16> = before.encode_utf16().collect();
                match fs_patch::apply_hunks(&units, hunks) {
                    fs_patch::ApplyHunksResult::V1(failed) => {
                        let failure = failed.f_failure;
                        let first = failure.f_pattern.first().map(text).unwrap_or_default();
                        let characters: Vec<char> = first.chars().collect();
                        let preview = if characters.len() > 80 {
                            format!("{}…", characters[..80].iter().collect::<String>())
                        } else {
                            first
                        };
                        let line = failure.f_hunkLineNumber.get() as u64;
                        let stage = match failure.f_stage {
                            Stage::V0 => "context",
                            Stage::V1 => "oldLines",
                        };
                        Ok(Some(Failure {
                            code: "FS_PATCH_MISMATCH".into(),
                            message: format!(
                                "cannot patch \"{}\": hunk at patch line {line} ({stage}) does not match — {preview}",
                                target.display_path
                            ),
                            hunk_line: Some(line),
                        }))
                    }
                    fs_patch::ApplyHunksResult::V0(applied) => {
                        let after = text(&applied.f_after);
                        if let Effect::Move(destination, _) = &operation.effect {
                            self.publish(destination, Some(after));
                            self.publish(target, None);
                        } else {
                            self.publish(target, Some(after));
                        }
                        Ok(None)
                    }
                }
            }
        }
    }
}

/// `unchanged(ctx, before)`.
async fn unchanged(fs: &OffFs, before: &[(FsTarget, Option<FsInfo>)]) -> bool {
    for (target, info) in before {
        match fs.stat(target, None).await {
            Ok(after) => {
                if after.map(|a| a.version) != info.as_ref().map(|i| i.version.clone()) {
                    return false;
                }
            }
            Err(_) => return false,
        }
    }
    true
}

impl Run<'_> {
    /// `commitPatch`.
    async fn commit(&self, operations: Vec<Planned>) -> Result<Report, ToolFailure> {
        let mut outcomes: Vec<Outcome> = operations.iter().map(|op| Outcome::Skipped(op.record.clone())).collect();
        let mut cancelled = false;
        let exec = actor(self.call);
        for (index, operation) in operations.iter().enumerate() {
            if *self.call.signal.borrow() {
                cancelled = true;
                break;
            }
            let mut started = false;
            let mut before: Vec<(FsTarget, Option<FsInfo>)> = Vec::new();
            let mut failure_path = operation.target.display_path.clone();
            let target = &operation.target;
            let record = operation.record.clone();
            let attempt: Result<Outcome, FsError> = async {
                let mutation_targets: Vec<&FsTarget> = match &operation.effect {
                    Effect::Move(destination, _) => vec![destination, target],
                    _ => vec![target],
                };
                for t in mutation_targets {
                    before.push((t.clone(), self.fs.stat(t, self.signal()).await?));
                }
                Ok::<Outcome, FsError>(match &operation.effect {
                    Effect::Add(content) => {
                        let intent = self.destination_intent(target).await?;
                        started = true;
                        let result = self.fs.write_text(target, content, intent.as_ref(), self.signal(), self.policy).await?;
                        observed(&self.env.ctx, target, &FsObservation::Present(result.version), &exec)?;
                        Outcome::Completed(
                            record.clone(),
                            vec![Change {
                                path: self.fs.process_path(target),
                                before: result.before,
                                after: Some(result.after),
                            }],
                        )
                    }
                    Effect::Update(hunks) => {
                        let intent = self.source_intent(target, false).await?;
                        started = true;
                        let (job_target, hunks, intent, signal, policy) =
                            (target.clone(), hunks.clone(), intent, self.signal().cloned(), self.policy.cloned());
                        let result = self
                            .fs
                            .run(move |fs| fs.patch_text(&job_target, &hunks, intent.as_ref(), signal.as_ref(), policy.as_ref()))
                            .await?;
                        observed(&self.env.ctx, target, &FsObservation::Present(result.version), &exec)?;
                        Outcome::Completed(
                            record.clone(),
                            vec![Change {
                                path: self.fs.process_path(target),
                                before: Some(result.before),
                                after: Some(result.after),
                            }],
                        )
                    }
                    Effect::Delete => {
                        let intent = self.source_intent(target, true).await?;
                        started = true;
                        let (job_target, signal, policy) = (target.clone(), self.signal().cloned(), self.policy.cloned());
                        let result = self
                            .fs
                            .run(move |fs| fs.delete_file(&job_target, intent.as_ref(), signal.as_ref(), policy.as_ref()))
                            .await?;
                        observed(&self.env.ctx, target, &FsObservation::Absent, &exec)?;
                        Outcome::Completed(
                            record.clone(),
                            vec![Change {
                                path: self.fs.process_path(target),
                                before: result.before,
                                after: None,
                            }],
                        )
                    }
                    Effect::Move(destination, hunks) => {
                        let expected_source = self.source_intent(target, false).await?;
                        failure_path = destination.display_path.clone();
                        let expected_destination = self.destination_intent(destination).await?;
                        started = true;
                        let (source, job_destination, hunks, signal, policy) =
                            (target.clone(), destination.clone(), hunks.clone(), self.signal().cloned(), self.policy.cloned());
                        let result = self
                            .fs
                            .run(move |fs| {
                                fs.move_file(
                                    &source,
                                    &job_destination,
                                    &FsMoveOptions {
                                        hunks: Some(&hunks),
                                        expected_source,
                                        expected_destination,
                                    },
                                    signal.as_ref(),
                                    policy.as_ref(),
                                )
                            })
                            .await?;
                        let mut changes = vec![Change {
                            path: self.fs.process_path(destination),
                            before: result.destination.before.clone(),
                            after: Some(result.destination.after.clone()),
                        }];
                        observed(
                            &self.env.ctx,
                            destination,
                            &FsObservation::Present(result.destination.version.clone()),
                            &exec,
                        )?;
                        match result.source_failure {
                            None => {
                                observed(&self.env.ctx, target, &FsObservation::Absent, &exec)?;
                                changes.push(Change {
                                    path: self.fs.process_path(target),
                                    before: result.source_before,
                                    after: None,
                                });
                                Outcome::Completed(record.clone(), changes)
                            }
                            Some(source_failure) => {
                                let error = FsError::new(source_failure.message, source_failure.code);
                                Outcome::Failed(
                                    record.clone(),
                                    patch_failure(self.sandbox, self.policy, error, &target.display_path),
                                    changes,
                                )
                            }
                        }
                    }
                })
            }
            .await;
            let outcome = match attempt {
                Ok(outcome) => outcome,
                Err(error) if error.foreign.is_some() => return Err(error.into()),
                Err(error) => {
                    let code = error.code;
                    let failure = patch_failure(self.sandbox, self.policy, error, &failure_path);
                    let uncertain = started
                        && (code == FsErrorCode::Aborted || (code == FsErrorCode::IoError && !unchanged(self.fs, &before).await));
                    if uncertain {
                        Outcome::Unknown(
                            record.clone(),
                            Failure {
                                message: format!("{} — re-read the affected files before retrying", failure.message),
                                ..failure
                            },
                        )
                    } else {
                        Outcome::Failed(record.clone(), failure, Vec::new())
                    }
                }
            };
            let completed = matches!(outcome, Outcome::Completed(..));
            outcomes[index] = outcome;
            if !completed {
                cancelled = *self.call.signal.borrow();
                break;
            }
        }
        let mut affected: Vec<String> = Vec::new();
        for outcome in &outcomes {
            if let Outcome::Completed(_, changes) | Outcome::Failed(_, _, changes) = outcome {
                for change in changes {
                    if !affected.contains(&change.path) {
                        affected.push(change.path.clone());
                    }
                }
            }
        }
        Ok(Report::Commit {
            outcomes,
            affected_paths: affected,
            cancelled,
        })
    }
}

/// `executePatch(ctx, sandbox, exec, { patch, sandboxPolicy })`.
pub(super) async fn execute_patch(
    env: &Env,
    fs: &OffFs,
    sandbox: &FsSandboxController,
    call: &ToolInvocation,
    patch: &str,
    policy: Option<&SandboxExecutionPolicy>,
) -> Result<Report, ToolFailure> {
    let units: Vec<u16> = patch.encode_utf16().collect();
    let parsed = match fs_patch::parse_patch(&units) {
        Ok(parsed) => parsed,
        Err(error) => {
            return Ok(Report::Syntax(Failure {
                code: "PATCH_SYNTAX".into(),
                message: text(&error.message()),
                hunk_line: None,
            }))
        }
    };
    let run = Run {
        env,
        fs,
        sandbox,
        call,
        policy,
    };
    let (operations, mut refusals) = run.plan(parsed).await?;
    let mut preflight = Preflight {
        run: &run,
        failure_path: String::new(),
        states: HashMap::new(),
    };
    for operation in &operations {
        if let Some(failure) = preflight.check(operation).await? {
            refusals.push(Refusal {
                operation: operation.record.clone(),
                failure,
            });
        }
    }
    if !refusals.is_empty() {
        refusals.sort_by_key(|refusal| refusal.operation.index);
        return Ok(Report::Preflight(refusals));
    }
    run.commit(operations).await
}

/// `rejection(code, message)`.
fn rejection(code: &str, message: String) -> ToolFailure {
    if code == "PATCH_SYNTAX" || code == "PATCH_SYMLINK_SOURCE" {
        ToolFailure::named(message, "PatchToolError", code)
    } else {
        ToolFailure::named(message, "FsError", code)
    }
}

/// `refusalError(...refusals)`.
fn refusal_error(refusals: &[Refusal]) -> ToolFailure {
    let lines: Vec<String> = refusals
        .iter()
        .map(|refusal| {
            format!(
                "- operation {} ({} {}, patch line {}): {}",
                refusal.operation.index + 1,
                refusal.operation.kind,
                refusal.operation.path,
                refusal.operation.patch_line,
                refusal.failure.message
            )
        })
        .collect();
    rejection(
        &refusals[0].failure.code,
        format!(
            "Patch rejected before any change ({} problems):\n{}",
            refusals.len(),
            lines.join("\n")
        ),
    )
}

/// One operation of the tool value.
#[derive(Clone, Debug)]
pub struct ValueOperation {
    pub record: Record,
    pub status: &'static str,
    pub failure: Option<Failure>,
    pub changes: Option<Vec<Change>>,
}

/// `PatchToolValue`.
#[derive(Clone, Debug)]
pub struct PatchValue {
    pub cancelled: bool,
    pub operations: Vec<ValueOperation>,
    pub affected_paths: Vec<String>,
}

/// `patchToolValue(report)`.
pub fn patch_tool_value(report: Report) -> Result<PatchValue, ToolFailure> {
    let (outcomes, affected_paths, cancelled) = match report {
        Report::Syntax(failure) => return Err(rejection(&failure.code, failure.message)),
        Report::Preflight(refusals) => return Err(refusal_error(&refusals)),
        Report::Commit {
            outcomes,
            affected_paths,
            cancelled,
        } => (outcomes, affected_paths, cancelled),
    };
    if let Some(Outcome::Failed(record, failure, changes)) = outcomes.first() {
        if changes.is_empty() && outcomes[1..].iter().all(|o| matches!(o, Outcome::Skipped(_))) {
            return Err(refusal_error(&[Refusal {
                operation: record.clone(),
                failure: failure.clone(),
            }]));
        }
    }
    let operations = outcomes
        .into_iter()
        .map(|outcome| match outcome {
            Outcome::Completed(record, changes) => ValueOperation {
                record,
                status: "completed",
                failure: None,
                changes: Some(changes),
            },
            Outcome::Failed(record, failure, changes) => ValueOperation {
                record,
                status: "failed",
                failure: Some(failure),
                changes: Some(changes),
            },
            Outcome::Unknown(record, failure) => ValueOperation {
                record,
                status: "unknown",
                failure: Some(failure),
                changes: None,
            },
            Outcome::Skipped(record) => ValueOperation {
                record,
                status: "skipped",
                failure: None,
                changes: None,
            },
        })
        .collect();
    Ok(PatchValue {
        cancelled,
        operations,
        affected_paths,
    })
}

fn stopped(value: &PatchValue) -> bool {
    value.cancelled || value.operations.iter().any(|op| op.status != "completed")
}

fn completed_lines(operations: &[ValueOperation]) -> Vec<String> {
    let mut lines = Vec::new();
    for kind in ["add", "update", "delete"] {
        for op in operations {
            let op_kind = if op.record.kind == "move" { "update" } else { op.record.kind };
            if op.status == "completed" && op_kind == kind {
                let letter = match kind {
                    "add" => 'A',
                    "delete" => 'D',
                    _ => 'M',
                };
                lines.push(format!("{letter} {}", op.record.destination.as_ref().unwrap_or(&op.record.path)));
            }
        }
    }
    lines
}

/// `renderPatch(value)`.
pub fn render_patch(value: &PatchValue) -> String {
    if !stopped(value) {
        if value.operations.is_empty() {
            return "Success. No operations in patch.".into();
        }
        let mut lines = vec!["Success. Updated the following files:".to_owned()];
        lines.extend(completed_lines(&value.operations));
        return lines.join("\n");
    }
    let completed = value.operations.iter().filter(|op| op.status == "completed").count();
    let mut lines = vec![format!(
        "Patch stopped after {completed} of {} operations.",
        value.operations.len()
    )];
    if completed > 0 {
        lines.push("Completed:".into());
        lines.extend(completed_lines(&value.operations));
    }
    for (status, title) in [("failed", "Failed:"), ("unknown", "Outcome unknown:"), ("skipped", "Not executed:")] {
        let operations: Vec<&ValueOperation> = value.operations.iter().filter(|op| op.status == status).collect();
        if operations.is_empty() {
            continue;
        }
        lines.push(title.into());
        for op in operations {
            let label = format!("- operation {} ({} {}", op.record.index + 1, op.record.kind, op.record.path);
            if status == "skipped" {
                lines.push(format!("{label})"));
                continue;
            }
            let destination = op.record.destination.as_ref().map(|d| format!(" -> {d}")).unwrap_or_default();
            let message = op.failure.as_ref().map(|f| f.message.as_str()).unwrap_or("undefined");
            lines.push(format!("{label}{destination}, patch line {}): {message}", op.record.patch_line));
            if status == "failed" && op.record.kind == "move" && op.changes.as_ref().is_some_and(|c| !c.is_empty()) {
                lines.push(format!(
                    "  destination {} was written; source {} remains",
                    op.record.destination.as_deref().unwrap_or("undefined"),
                    op.record.path
                ));
            }
        }
    }
    lines.join("\n")
}

/// `patchPresentationMeta(value)`.
pub fn presentation_meta(value: &PatchValue) -> Value {
    let mut diffs = Vec::new();
    for op in &value.operations {
        if op.status != "completed" && op.status != "failed" {
            continue;
        }
        for change in op.changes.iter().flatten() {
            match (&change.before, &change.after) {
                (None, _) => {}
                (Some(before), None) => diffs.push(json!({"path": change.path, "oldText": before, "newText": ""})),
                (Some(before), Some(after)) => {
                    diffs.extend(compute_hunk_diffs(&change.path, before, after).iter().map(|d| d.to_json()))
                }
            }
        }
    }
    json!({"diffs": diffs, "stopped": stopped(value)})
}
