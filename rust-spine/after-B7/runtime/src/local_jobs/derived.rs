// Generated from the pinned local job registry record operations.
const RETAIN_BYTES: u64 = 262144;
const SETTLED_RETAIN_BYTES: u64 = 16384;
const DEFAULT_POLL_MS: u64 = 150;
const DEFAULT_MAX_ACTIVE: u64 = 10;
const OWNER_REGISTRY_MISSING: &str = "background job ownership requires the agent registry (load @deepseek-ai/dsh-agent)";
const CONTROLLER_MISSING: &str = "background jobs unavailable: no job controller serves this agent (load @deepseek-ai/dsh-tool-jobs in its composition)";
const OWNER_NOT_LIVE_PREFIX: &str = "session \"";
const OWNER_NOT_LIVE_SUFFIX: &str = "\" has no live agent (background job owner must be live)";
const LIMIT_PREFIX: &str = "background job limit reached for this owner (limit: ";
const LIMIT_SUFFIX: &str = "); use job_kill to stop an unneeded job, wait for it to finish, then retry";
const OWNER_DISPOSED: &str = "owner disposed";
const WAIT_TIMEOUT_PREFIX: &str = "invalid wait timeout: expected a positive number of milliseconds, got ";
const WAIT_ABORTED: &str = "wait aborted";
const TEARDOWN_CANCEL_PREFIX: &str = "cancel threw during teardown; work may be orphaned: ";
const SERVICE_DISPOSED: &str = "jobs service disposed";

impl Status {
    fn terminal(self) -> bool {
        matches!(self, Self::Completed | Self::Killed | Self::Failed)
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Running => "running",
            Self::Stopping => "stopping",
            Self::Completed => "completed",
            Self::Killed => "killed",
            Self::Failed => "failed",
        }
    }
}

impl Record {
    fn visible_to(&self, caller: Option<&WireText>) -> bool {
        self.registration.owner.as_ref().is_none_or(|owner| Some(owner) == caller)
    }

    fn view(&self) -> View {
        let entry = &self.registration;
        let spill_paths = self.spill_paths.iter().flatten().cloned()
            .collect::<indexmap::IndexSet<_>>().into_iter().collect();
        View {
            id: entry.id.clone(), kind: entry.kind.clone(), label: entry.label.clone(),
            owner: entry.owner.clone(), output_limit_bytes: entry.output_limit_bytes,
            status: self.status, progress: self.progress.clone(), detail: self.detail.clone(),
            exit_code: self.exit_code, started_at: entry.started_at, finished_at: self.finished_at,
            output: OutputView { total: self.output.total(), earliest: self.output.earliest(), spill_paths },
        }
    }

    fn read(&mut self) -> Read {
        let read = self.output.read_from(self.model_cursor);
        self.model_cursor = self.output.total();
        let result = if self.status.terminal() && !self.result_delivered {
            self.result.clone()
        } else {
            None
        };
        if result.is_some() {
            self.result_delivered = true;
        }
        if self.status.terminal() {
            self.output.trim(self.settled_retain_bytes);
        }
        Read { chunks: read.chunks, lossy: read.lossy, result, job: self.view() }
    }

    fn settle(&mut self, outcome: Outcome, finished_at: u64) -> bool {
        if self.status.terminal() {
            return false;
        }
        self.status = match outcome.status {
            TerminalStatus::Completed => Status::Completed,
            TerminalStatus::Killed => Status::Killed,
            TerminalStatus::Failed => Status::Failed,
        };
        if let Some(reason) = self.kill_reason.as_ref().filter(|_| self.status == Status::Killed) {
            self.detail = Some(match outcome.detail {
                Some(mut detail) => {
                    detail.0.extend([59, 32]);
                    detail.0.extend_from_slice(&reason.0);
                    detail
                }
                None => reason.clone(),
            });
        } else if outcome.detail.is_some() {
            self.detail = outcome.detail;
        }
        self.progress = None;
        self.exit_code = outcome.exit_code;
        self.result = outcome.result;
        self.finished_at = Some(finished_at);
        self.output.trim(self.settled_retain_bytes.max(self.output.total() - self.model_cursor));
        true
    }
}

impl LocalJobs {
    pub fn list(&self, caller: Option<&WireText>) -> Vec<View> {
        self.records.lock().unwrap().values().filter_map(|job| {
            let record = job.0.lock().unwrap();
            record.visible_to(caller).then(|| record.view())
        }).collect()
    }

    fn expect(&self, id: &WireText, caller: Option<&WireText>) -> Result<Producer, AccessError> {
        let job = self.records.lock().unwrap().get(id).cloned().ok_or_else(|| AccessError {
            code: "JOB_NOT_FOUND", message: format!("unknown job {}", String::from_utf16_lossy(&id.0)),
        })?;
        if !job.0.lock().unwrap().visible_to(caller) {
            return Err(AccessError {
                code: "JOB_FOREIGN_SESSION",
                message: format!("job {} belongs to another session", String::from_utf16_lossy(&id.0)),
            });
        }
        Ok(job)
    }

    pub fn get(&self, id: &WireText, caller: Option<&WireText>) -> Result<View, AccessError> {
        let job = self.expect(id, caller)?;
        let record = job.0.lock().unwrap();
        Ok(record.view())
    }

    pub fn read(&self, id: &WireText, caller: Option<&WireText>) -> Result<Read, AccessError> {
        let job = self.expect(id, caller)?;
        let mut record = job.0.lock().unwrap();
        Ok(record.read())
    }

    pub fn read_at(&self, id: &WireText, from: u64, caller: Option<&WireText>) -> Result<OutputRead, AccessError> {
        let job = self.expect(id, caller)?;
        if from > 9_007_199_254_740_991 {
            return Err(AccessError { code: "INVALID_OFFSET", message: format!("invalid output read offset: expected a non-negative safe integer, got {from}") });
        }
        let record = job.0.lock().unwrap();
        Ok(record.output.read_from(from))
    }
}

impl JobRoster for LocalJobs {
    fn list_statuses(&self, caller: Option<&WireText>) -> Result<Vec<String>, String> {
        Ok(self.list(caller).into_iter().map(|job| job.status.as_str().to_owned()).collect())
    }
}
