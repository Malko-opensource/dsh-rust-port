import ts from 'typescript';
import {rustString} from './contracts.mjs';

export const jobsSource='packages/jobs/jobs-local/src/index.ts';
export const jobsTarget='runtime/src/local_jobs/derived.rs';

export function localJobRecords(bytes) {
  const tree=ts.createSourceFile(jobsSource,bytes.toString(),ts.ScriptTarget.Latest,true);
  const service=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==='LocalJobRegistry');
  if(!service||tree.parseDiagnostics.length)throw Error('Missing local job registry');
  const methods=new Map(service.members.filter(ts.isMethodDeclaration).map(node=>[node.name.getText(),node.body]));
  const printer=ts.createPrinter({removeComments:true});
  function guard(name,fragments) {
    const body=methods.get(name);
    if(!body)throw Error('Missing local job method '+name);
    const emitted=printer.printNode(ts.EmitHint.Unspecified,body,tree).replace(/\s+/gu,' ');
    let from=0;
    for(const part of fragments){
      const at=emitted.indexOf(part,from);
      if(at<0)throw Error('Unmapped local job '+name+': '+part);
      from=at+part.length;
    }
  }
  const terminal=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='isTerminal');
  const terminalBody=terminal?.body&&printer.printNode(ts.EmitHint.Unspecified,terminal.body,tree).replace(/\s+/gu,' ');
  if(!terminalBody?.includes("return status === 'completed' || status === 'killed' || status === 'failed'"))
    throw Error('Unmapped terminal job states');
  guard('list',['this.store.values()', 'job.owner === undefined || job.owner.id === caller', 'this.view(job)']);
  guard('expect',['this.store.get(id)', "throw new JobError(`unknown job ${id}`, 'JOB_NOT_FOUND')", 'this.assertAccess(job, caller)']);
  guard('assertAccess',['job.owner !== undefined && job.owner.id !== caller', "throw new JobError(`job ${job.id} belongs to another session`, 'JOB_FOREIGN_SESSION')"]);
  guard('get',['this.view(this.expect(id, caller))']);
  guard('read',['this.readJob(this.expect(id, caller))']);
  guard('readAt',['this.expect(id, caller)', '!Number.isSafeInteger(from) || from < 0','job.ring.readFrom(from)']);
  guard('view',['new Set(job.spillPaths.filter(', 'id: job.id', 'kind: job.kind', 'label: job.label',
    '{ owner }', '{ outputLimitBytes: job.outputLimitBytes }','status: job.status', '{ progress: job.state.progress }',
    '{ detail: job.detail }','{ exitCode: job.exitCode }','startedAt: job.startedAt','{ finishedAt: job.finishedAt }',
    'total: job.ring.total', 'earliest: job.ring.earliest', '{ spillPaths }']);
  guard('readJob',['job.ring.readFrom(job.modelCursor)', 'job.modelCursor = job.ring.total',
    'isTerminal(job.status) && !job.resultDelivered ? job.result : undefined',
    'if (result !== undefined) job.resultDelivered = true',
    'if (isTerminal(job.status)) job.ring.trim(this.settledRetainBytes)','job: this.view(job)']);
  guard('killJob',['if (isTerminal(job.status))', 'job.cancel(reason)', "job.status = 'stopping'",
    'if (reason !== undefined) job.killReason = reason']);
  guard('settle',['if (isTerminal(job.status)) return','job.status = outcome.status',
    "outcome.status === 'killed' && job.killReason !== undefined",
    '`${outcome.detail}; ${job.killReason}`','job.state.progress = undefined','job.exitCode = outcome.exitCode',
    'job.result = outcome.result','job.finishedAt = Date.now()',
    'job.ring.trim(Math.max(this.settledRetainBytes, job.ring.total - job.modelCursor))']);
  guard('appendRing',['isTerminal(job.status)','ring.append(text, options, this.retainBytes)']);
  guard('updateProgress',['isTerminal(job.status)','state.progress = line']);
  guard('start',[
    'this.resolveOwner(spec.owner)', 'this.servesOwner(owner)', 'spec.kind.length === 0',
    'spec.label.length === 0', 'Number.isSafeInteger(spec.outputLimitBytes)', 'this.activeJobCount(owner)',
    'spec.run(handle)', 'this.store.set(id, job)', 'this.recordSessionEvent(job)',
    'const producerDone = hooks.done.then(', 'this.guardSource(job, source)',
    'Promise.race([producerDone, settled])', 'await job.pump.done', 'this.settle(job, outcome',
  ]);
  guard('resolveOwner', [
    'if (session === undefined) return undefined', "this.selfCtx.get('agents')",
    "'JOB_OWNER_REGISTRY_UNAVAILABLE'", 'agents.get(session)', "'JOB_OWNER_NOT_LIVE'",
  ]);
  guard('servesOwner', [
    'this.layers.global.controllers.isEmpty()', 'this.layers.chainLayers(owner === undefined ? undefined : scopeOf(owner.ctx))',
    '.some(layer => !layer.controllers.isEmpty())',
  ]);
  guard('activeJobCount', [
    'this.store.values()', "job.owner === owner && (job.status === 'running' || job.status === 'stopping')",
  ]);
  guard('start', [
    'this.ensureOwnerCleanup(owner)', 'this.activeJobCount(owner)', "'JOB_LIMIT_REACHED'",
    "randomUUID().replaceAll('-', '').slice(0, 16)", 'while (this.store.has(id))',
  ]);
  guard('attachController', ['Symbol(name)', 'layer.controllers.append(token)']);
  guard('ensureOwnerCleanup', ['this.ownerCleanups.has(owner)', 'owner.ctx.effect(', 'await this.disposeOwned(owner)', 'this.ownerCleanups.set(owner, detach)']);
  guard('disposeOwned', [
    'job.owner === owner', "this.cancelForTeardown(owned, 'owner disposed')",
    'await Promise.all(owned.map(job => job.settled))', 'this.drop(owned)',
  ]);
  guard('guardSource',[
    'let failed = false', "if (failed) return { text: '', nextOffset: fromByte, lossy: false }",
    'return source.read(fromByte)', 'failed = true', "return { text: '', nextOffset: fromByte, lossy: false }",
  ]);
  guard('waitJob',[
    '!Number.isFinite(timeoutMs) || timeoutMs <= 0', 'if (!isTerminal(job.status))',
    'if (signal?.aborted) throw waitAborted()', 'deadline(signal, timeoutMs, TASK_WAIT_TIMEOUT)',
    'job.waitResolvers.delete(onSettled)', 'timeoutOf(d.signal, TASK_WAIT_TIMEOUT) !== undefined',
    'resolve()', 'reject(waitAborted())', 'return this.view(job)',
  ]);
  guard('disposeAll',[
    'this.store.values()', "this.cancelForTeardown(all, 'jobs service disposed')",
    'await Promise.all(all.map(job => job.settled))', 'this.drop(all)',
  ]);
  guard('cancelForTeardown',[
    'if (isTerminal(job.status)) continue', 'job.cancel(reason)', "job.status = 'stopping'",
    'const detail = ', "this.settle(job, { status: 'failed', detail }, 'teardown', false)",
  ]);
  guard('recordSessionEvent',[
    'if (owner === undefined) return', 'jobId: job.id, owner: owner.id', 'kind: job.kind, label: job.label, startedAt: job.startedAt',
    "{ toolCall: job.toolCall }", "session.append('job/registered', data)", "session.append('job/settled', { ...data, ...settlement })",
    'catch (error: unknown)',
  ]);
  guard('settle',[
    'this.recordSessionEvent(job', 'this.settledRetainBytes', 'waitResolvers.clear()', 'resolveWait()',
    'job.markSettled()', "type: 'settled'", 'awaited: waitResolvers.length > 0', 'this.emitOutput(job)',
  ]);
  guard('remove', ['this.expect(id, caller)', 'if (!isTerminal(job.status))', 'this.drop([job])']);
  function prefix(method,pattern) {
    const value=methods.get(method).getText().match(pattern)?.[1];
    if(!value)throw Error('Unmapped local job '+method+' message');
    return rustString(value);
  }
  const invalidWait=prefix('waitJob',/`([^`]+)\$\{JSON\.stringify\(timeoutMs\)\}`/u);
  const failedCancel=prefix('cancelForTeardown',/`([^`]+)\$\{String\(error\)\}`/u);
  const disposed=prefix('disposeAll',/cancelForTeardown\(all, '([^']+)'\)/u);
  const ownerDisposed=prefix('disposeOwned',/cancelForTeardown\(owned, '([^']+)'\)/u);
  const noRegistry=prefix('resolveOwner',/new JobError\('([^']+)', 'JOB_OWNER_REGISTRY_UNAVAILABLE'\)/u);
  const noController=prefix('start',/'([^']+)',\s*'JOB_CONTROLLER_UNAVAILABLE'/u);
  function splitMessage(method,pattern) {
    const pieces=methods.get(method).getText().match(pattern)?.slice(1);
    if(!pieces)throw Error('Unmapped local job '+method+' interpolated message');
    return pieces.map(rustString);
  }
  const [ownerPrefix,ownerSuffix]=splitMessage('resolveOwner',/`([^`]+)\$\{session\}([^`]+)`, 'JOB_OWNER_NOT_LIVE'/u);
  const [limitPrefix,limitSuffix]=splitMessage('start',/`([^`]+)\$\{this\.maxConcurrentJobsPerOwner\}([^`]+)`,\s*'JOB_LIMIT_REACHED'/u);
  const abort=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='waitAborted');
  const abortMessage=abort?.getText().match(/new Error\('([^']+)'\)/u)?.[1];
  if(!abortMessage)throw Error('Unmapped job wait abort message');
  const locals=new Map(tree.statements.filter(ts.isVariableStatement).flatMap(node=>[...node.declarationList.declarations]).map(node=>[node.name.getText(),node.initializer]));
  function limit(name){
    const value=locals.get(name);
    if(!value||!ts.isBinaryExpression(value)||value.operatorToken.kind!==ts.SyntaxKind.AsteriskToken||
       !ts.isNumericLiteral(value.left)||!ts.isNumericLiteral(value.right))
      throw Error('Unmapped job ring byte limit '+name);
    return Number(value.left.text)*Number(value.right.text);
  }
  const live=limit('DEFAULT_RETAIN_BYTES');
  const settled=limit('DEFAULT_SETTLED_RETAIN_BYTES');
  function integer(name) {
    const value=locals.get(name);
    if(!value||!ts.isNumericLiteral(value))throw Error('Unmapped job configuration '+name);
    return Number(value.text);
  }
  return `// Generated from the pinned local job registry record operations.
const RETAIN_BYTES: u64 = ${live};
const SETTLED_RETAIN_BYTES: u64 = ${settled};
const DEFAULT_POLL_MS: u64 = ${integer('DEFAULT_PUMP_POLL_MS')};
const DEFAULT_MAX_ACTIVE: u64 = ${integer('DEFAULT_MAX_CONCURRENT_JOBS_PER_OWNER')};
const OWNER_REGISTRY_MISSING: &str = ${noRegistry};
const CONTROLLER_MISSING: &str = ${noController};
const OWNER_NOT_LIVE_PREFIX: &str = ${ownerPrefix};
const OWNER_NOT_LIVE_SUFFIX: &str = ${ownerSuffix};
const LIMIT_PREFIX: &str = ${limitPrefix};
const LIMIT_SUFFIX: &str = ${limitSuffix};
const OWNER_DISPOSED: &str = ${ownerDisposed};
const WAIT_TIMEOUT_PREFIX: &str = ${invalidWait};
const WAIT_ABORTED: &str = ${rustString(abortMessage)};
const TEARDOWN_CANCEL_PREFIX: &str = ${failedCancel};
const SERVICE_DISPOSED: &str = ${disposed};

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
`;
}
