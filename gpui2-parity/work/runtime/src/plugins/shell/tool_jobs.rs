//! `@deepseek-ai/dsh-tool-jobs` (packages/jobs/tool-jobs): the `job_output`,
//! `job_list` and `job_kill` tools, the job controller attachment, and
//! completion notices delivered to the owning agent (wakeup or quiet).
use super::jobs::JobsService;
use super::tool_support::{
    parameters_schema, parse_arguments, text_outcome, validate_args, Param, ParamType, ToolError,
};
use crate::leaf_modules::output_retention::{
    encode_utf8, Chunk as RetainChunk, TextRetainer, TextRetentionStrategy,
};
use crate::local_jobs::Kill;
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::agents::{AgentInboxClaimed, AgentInboxInserted, SessionEvent};
use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
use crate::plugin_host::registries::tools::{
    ToolDefinition, ToolExecution, ToolHandler, ToolInvocation, ToolOutcome, Tools, ToolsPreExecute,
};
use crate::plugin_host::registries::AgentRef;
use crate::plugin_host::{BoxFuture, Context};
use crate::plugins::agent_loop::{Agent, Agents};
use crate::session_inbox::InboxTarget;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::watch;

/// Whether two handles name the same live agent instance (`subject === agent`).
fn same_agent(left: &AgentRef, right: &AgentRef) -> bool {
    std::ptr::eq(Arc::as_ptr(left) as *const u8, Arc::as_ptr(right) as *const u8)
}

fn is_instance(agent: &Arc<Agent>, handle: &AgentRef) -> bool {
    std::ptr::eq(Arc::as_ptr(agent) as *const u8, Arc::as_ptr(handle) as *const u8)
}

pub const PACKAGE: &str = "@deepseek-ai/dsh-tool-jobs";
const CONTEXT_SUMMARY_MAX_CHARS: usize = 120;

/// `boundContextSummary`: at most 120 UTF-16 units, an ellipsis marking the cut.
pub fn bound_context_summary(summary: &str) -> String {
    let units: Vec<u16> = summary.encode_utf16().collect();
    if units.len() <= CONTEXT_SUMMARY_MAX_CHARS {
        return summary.to_owned();
    }
    format!("{}…", String::from_utf16_lossy(&units[..CONTEXT_SUMMARY_MAX_CHARS - 1]))
}

fn retain(text: &str, strategy: TextRetentionStrategy) -> String {
    let units: Vec<u16> = text.encode_utf16().collect();
    let Ok(mut retainer) = TextRetainer::new(strategy) else {
        return String::new();
    };
    if retainer.push(RetainChunk::Bytes(encode_utf8(&units))).is_err() {
        return String::new();
    }
    retainer
        .finish()
        .map(|retained| String::from_utf16_lossy(&retained.text))
        .unwrap_or_default()
}

fn retain_tail(text: &str, max_bytes: u64) -> String {
    retain(text, TextRetentionStrategy::Tail { max_bytes: max_bytes as f64 })
}

fn retain_head(text: &str, max_bytes: u64) -> String {
    retain(text, TextRetentionStrategy::Head { max_bytes: max_bytes as f64 })
}

fn bytes(text: &str) -> u64 {
    text.len() as u64
}

// ---------------------------------------------------------------- render.ts

/// `publicJob`: the model-facing job snapshot of a `JobView`.
pub fn public_job(job: &Value) -> Value {
    let mut out = json!({
        "id": job["id"],
        "kind": job["kind"],
        "label": job["label"],
        "status": job["status"],
    });
    let detail = job.get("progress").or_else(|| job.get("detail"));
    if let Some(detail) = detail.filter(|detail| !detail.is_null()) {
        out["detail"] = detail.clone();
    }
    out["startedAt"] = job["startedAt"].clone();
    if let Some(finished) = job.get("finishedAt").filter(|value| !value.is_null()) {
        out["finishedAt"] = finished.clone();
    }
    out
}

/// `statusLine`.
pub fn status_line(snapshot: &Value) -> String {
    let status = snapshot["status"].as_str().unwrap_or_default();
    match snapshot["detail"].as_str() {
        Some(detail) => format!("[status: {status}, {detail}]"),
        None => format!("[status: {status}]"),
    }
}

/// `renderModelDelta`: visible chunks merged, with the dropped-output notice.
pub fn render_model_delta(chunks: &[Value], lossy: bool, spill_paths: &[String]) -> String {
    let channel = |chunk: &Value| chunk["channel"].as_str().map(str::to_owned);
    let visible: Vec<&Value> = chunks
        .iter()
        .filter(|chunk| channel(chunk).as_deref() != Some("log"))
        .collect();
    let out: String = visible
        .iter()
        .filter(|chunk| channel(chunk).as_deref() != Some("stderr"))
        .filter_map(|chunk| chunk["text"].as_str())
        .collect();
    let err: String = visible
        .iter()
        .filter(|chunk| channel(chunk).as_deref() == Some("stderr"))
        .filter_map(|chunk| chunk["text"].as_str())
        .collect();
    let separator = if !out.is_empty() && !out.ends_with('\n') { "\n" } else { "" };
    let body = if err.is_empty() {
        out
    } else {
        format!("{out}{separator}[stderr]\n{err}")
    };
    if !lossy && !visible.iter().any(|chunk| chunk["gapBefore"] == json!(true)) {
        return body;
    }
    let notice = format!(
        "[some output was dropped from memory; full output: {}]",
        if spill_paths.is_empty() {
            "(unavailable)".to_owned()
        } else {
            spill_paths.join(", ")
        }
    );
    let separator = if !body.is_empty() && !body.ends_with('\n') { "\n" } else { "" };
    format!("{body}{separator}{notice}")
}

// ----------------------------------------------------------------- index.ts

fn spill_paths(job: &Value) -> Vec<String> {
    job["output"]["spillPaths"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|path| path.as_str().map(str::to_owned))
        .collect()
}

/// `readBody`: the model delta plus a final result, and the public job.
fn read_body(read: &Value) -> (String, Value) {
    let chunks = read["chunks"].as_array().cloned().unwrap_or_default();
    let delta = render_model_delta(&chunks, read["lossy"].as_bool().unwrap_or(false), &spill_paths(&read["job"]));
    let text = match read["result"].as_str() {
        None => delta,
        Some(result) => {
            let separator = if !delta.is_empty() && !delta.ends_with('\n') { "\n" } else { "" };
            format!("{delta}{separator}{result}")
        }
    };
    (text, public_job(&read["job"]))
}

/// `fitWithSuffix`.
fn fit_with_suffix(content: &str, suffix: &str, max_bytes: Option<u64>, omitted: &str) -> String {
    let complete = format!("{content}{suffix}");
    let Some(max_bytes) = max_bytes else {
        return complete;
    };
    if bytes(&complete) <= max_bytes {
        return complete;
    }
    let fixed = format!(
        "{}{suffix}",
        if content.ends_with(omitted.trim_start()) { "" } else { omitted }
    );
    let fixed_bytes = bytes(&fixed);
    if fixed_bytes >= max_bytes {
        return retain_tail(&fixed, max_bytes);
    }
    format!("{}{fixed}", retain_tail(content, max_bytes - fixed_bytes))
}

fn completion_summary(job: &Value) -> String {
    bound_context_summary(&format!(
        "{} {} {}",
        job["kind"].as_str().unwrap_or_default(),
        job["label"].as_str().unwrap_or_default(),
        status_line(&public_job(job))
    ))
}

fn notice_detail(job: &Value) -> String {
    let text = job["label"].as_str().unwrap_or_default().trim_start();
    let label = match text.find('\n') {
        None => bound_context_summary(text),
        Some(newline) => bound_context_summary(&format!("{}…", &text[..newline])),
    };
    format!(
        " ({}: {label}) finished {}",
        job["kind"].as_str().unwrap_or_default(),
        status_line(&public_job(job))
    )
}

fn output_limit(job: &Value) -> Option<u64> {
    job["outputLimitBytes"].as_u64()
}

fn inline_completion_notice(job: &Value, output: &str, max_bytes: u64) -> Option<String> {
    let head = format!("background job {}{}", job["id"].as_str().unwrap_or_default(), notice_detail(job));
    let text = if output.is_empty() {
        format!("{head}. No new output.")
    } else {
        format!("{head}. Output:\n{}", output.strip_suffix('\n').unwrap_or(output))
    };
    let size = bytes(&text);
    (size <= max_bytes && output_limit(job).is_none_or(|limit| size <= limit)).then_some(text)
}

fn fit_completion_notice(job: &Value) -> String {
    let prefix = format!("background job {}", job["id"].as_str().unwrap_or_default());
    let detail = notice_detail(job);
    let action = "\nDone; job_output.";
    let complete = format!("{prefix}{detail}. Read its output with job_output.");
    let Some(max_bytes) = output_limit(job) else {
        return complete;
    };
    if bytes(&complete) <= max_bytes {
        return complete;
    }
    let omitted = "\n[notice truncated]";
    let fixed = format!("{prefix}{omitted}{action}");
    let fixed_bytes = bytes(&fixed);
    if fixed_bytes <= max_bytes {
        return if fixed_bytes == max_bytes {
            fixed
        } else {
            format!("{prefix}{}{omitted}{action}", retain_head(&detail, max_bytes - fixed_bytes))
        };
    }
    let compact = format!("{prefix}{action}");
    if bytes(&compact) <= max_bytes {
        return compact;
    }
    let recovery = "background job ended; use job_list for id.";
    if bytes(recovery) <= max_bytes {
        return recovery.into();
    }
    retain_head("job_list", max_bytes)
}

fn single_text(outcome: &ToolOutcome) -> Option<String> {
    match outcome.content.as_slice() {
        [block] if block["type"] == "text" => block["text"].as_str().map(str::to_owned),
        _ => None,
    }
}

fn validate_job_id(value: &str) -> Result<(), ToolError> {
    if value.is_empty() {
        return Err(ToolError::args(&[format!(
            "invalid job_id: expected a non-empty string, got {}",
            Value::String(value.to_owned())
        )]));
    }
    Ok(())
}

/// Validated configuration (`Config`).
#[derive(Clone, Debug)]
pub struct ToolJobsConfig {
    pub wait_timeout_ms: f64,
    pub max_wait_timeout_ms: f64,
    pub wakeup: bool,
    pub max_consecutive_wakes: Option<f64>,
    pub inline_output_bytes: u64,
}

impl ToolJobsConfig {
    pub fn from_value(config: &Value) -> Result<Self, String> {
        let number = |key: &str, default: Option<f64>| -> Result<Option<f64>, String> {
            match config.get(key) {
                None | Some(Value::Null) => Ok(default),
                Some(value) => {
                    let number = value
                        .as_f64()
                        .ok_or_else(|| format!("expected number at {key} but got {value}"))?;
                    if number < 1.0 {
                        return Err(format!("expected {key} to be greater than or equal to 1"));
                    }
                    Ok(Some(number))
                }
            }
        };
        let delivery = match config.get("completionDelivery") {
            None | Some(Value::Null) => "wakeup",
            Some(Value::String(value)) if value == "quiet" || value == "wakeup" => value.as_str(),
            Some(other) => return Err(format!("expected completionDelivery to be one of \"quiet\", \"wakeup\" but got {other}")),
        };
        let inline = match config.get("inlineOutputBytes") {
            None | Some(Value::Null) => 2048,
            Some(value) => value
                .as_u64()
                .ok_or_else(|| format!("expected inlineOutputBytes to be a natural number but got {value}"))?,
        };
        let parsed = Self {
            wait_timeout_ms: number("waitTimeoutMs", Some(30_000.0))?.unwrap_or(30_000.0),
            max_wait_timeout_ms: number("maxWaitTimeoutMs", Some(600_000.0))?.unwrap_or(600_000.0),
            wakeup: delivery == "wakeup",
            max_consecutive_wakes: number("maxConsecutiveWakes", None)?,
            inline_output_bytes: inline,
        };
        if parsed.wait_timeout_ms > parsed.max_wait_timeout_ms {
            return Err(format!(
                "tool-jobs: waitTimeoutMs ({}) exceeds maxWaitTimeoutMs ({})",
                super::signal::js_number(parsed.wait_timeout_ms),
                super::signal::js_number(parsed.max_wait_timeout_ms)
            ));
        }
        if let Some(budget) = parsed.max_consecutive_wakes {
            if budget.trunc() != budget || budget > 9_007_199_254_740_991.0 {
                return Err(format!(
                    "tool-jobs: maxConsecutiveWakes ({}) must be a whole number of turns",
                    super::signal::js_number(budget)
                ));
            }
        }
        Ok(parsed)
    }
}

/// `PendingNotice`.
struct PendingNotice {
    owner: String,
    message_id: String,
    inline: bool,
    held: Option<String>,
}

/// The `job_kill` calls in flight for one job, and a settlement held until
/// their outcome is known.
#[derive(Default)]
struct KillWindow {
    in_flight: usize,
    accepted: bool,
    held: Option<Value>,
}

#[derive(Default)]
struct State {
    pending: HashMap<String, PendingNotice>,
    killed_by_model: HashSet<String>,
    kills: HashMap<String, KillWindow>,
    /// Every settlement handed to delivery, in order (test record).
    #[cfg(test)]
    delivered: Vec<String>,
    released_reads: HashMap<String, usize>,
    suppressed: HashMap<String, Value>,
    /// Jobs a consuming read already reported finished before their
    /// settlement reached delivery: that read was their delivery (in the
    /// original the settlement is delivered in the same turn as it lands).
    read_settled: HashSet<String>,
    /// The producer limit seen at `tools/pre-execute`, per execution (agent
    /// id, call id): `outputLimits`, read again by `finalizeContent`.
    output_limits: HashMap<(String, String), u64>,
    /// Turns opened by completion wakes, per exact agent instance (`WeakMap<Agent, number>`).
    spent_wakes: Vec<(Weak<Agent>, f64)>,
}

impl State {
    fn wakes_of(&mut self, agent: &Arc<Agent>) -> &mut f64 {
        self.spent_wakes.retain(|(known, _)| known.strong_count() > 0);
        let index = match self
            .spent_wakes
            .iter()
            .position(|(known, _)| std::ptr::eq(known.as_ptr(), Arc::as_ptr(agent)))
        {
            Some(index) => index,
            None => {
                self.spent_wakes.push((Arc::downgrade(agent), 0.0));
                self.spent_wakes.len() - 1
            }
        };
        &mut self.spent_wakes[index].1
    }

    fn reset_wakes(&mut self, agent: &AgentRef) {
        let target = Arc::as_ptr(agent) as *const u8;
        self.spent_wakes
            .retain(|(known, _)| known.strong_count() > 0 && known.as_ptr() as *const u8 != target);
    }
}

struct Shared {
    ctx: Context,
    jobs: Arc<JobsService>,
    config: ToolJobsConfig,
    state: Mutex<State>,
    /// Makes a notice's registration and inbox insertion one step with
    /// respect to `job_output` acknowledging it (one synchronous turn in the
    /// original).
    delivery: Mutex<()>,
}

fn live_agent(ctx: &Context, id: &str) -> Option<Arc<Agent>> {
    ctx.get::<Agents>("agents")?.get(id)
}

/// The durable half of `agent.inject` / `agent.followup`: the inbox insert,
/// with the same reentry refusal, but without dispatching inbox listeners
/// (the caller pumps them, and wakes a follow-up, once its lock is released).
fn queue_without_dispatch(agent: &Agent, message: &Value, target: InboxTarget) -> Result<(), String> {
    if agent.publishing_on_current_thread() {
        return Err("session append cannot reenter while another append is being published".into());
    }
    let raw = serde_json::value::to_raw_value(message).map_err(|error| error.to_string())?;
    let message = crate::session_inbox::InboxMessage::from_json(raw)?;
    agent.session().append_inbox(target, message)
}

impl Shared {
    /// `beginReleasedRead`: hold settlement delivery while a released read is pending.
    fn begin_released_read(self: &Arc<Self>, id: &str) -> ReleasedRead {
        *self
            .state
            .lock()
            .unwrap()
            .released_reads
            .entry(id.to_owned())
            .or_default() += 1;
        ReleasedRead {
            shared: self.clone(),
            id: id.to_owned(),
        }
    }

    /// `deliverSettlement`.
    fn deliver_settlement(&self, event: &Value) {
        let job = &event["job"];
        let Some(owner) = job["owner"].as_str() else {
            return;
        };
        if event["cause"] == "teardown" {
            return;
        }
        let id = job["id"].as_str().unwrap_or_default().to_owned();
        // The pending registration and the durable inbox insert are one step
        // under `delivery`, as they are one synchronous turn in the original;
        // inbox listeners run after it is released, so a listener that reads
        // a job (`job_output`) never reenters it.
        let delivery = self.delivery.lock().unwrap();
        if self.state.lock().unwrap().read_settled.remove(&id) {
            return;
        }
        #[cfg(test)]
        self.state.lock().unwrap().delivered.push(id.clone());
        let Some(agent) = live_agent(&self.ctx, owner) else {
            return;
        };
        let inline_bytes = self.config.inline_output_bytes;
        let held = (inline_bytes > 0 && job["output"]["total"].as_u64().unwrap_or(u64::MAX) <= inline_bytes)
            .then(|| self.jobs.read(&id, Some(owner)).ok())
            .flatten()
            .map(|read| read_body(&read).0);
        let inline = held
            .as_ref()
            .and_then(|held| inline_completion_notice(job, held, inline_bytes));
        let message_id = uuid::Uuid::new_v4().to_string();
        let message = json!({
            "content": [{"type": "text", "text": inline.clone().unwrap_or_else(|| fit_completion_notice(job))}],
            "source": {"kind": "tool-jobs", "form": "notice", "summary": completion_summary(job)},
            "role": "user",
            "id": message_id,
        });
        let wake = {
            let mut state = self.state.lock().unwrap();
            state.pending.insert(
                id,
                PendingNotice {
                    owner: owner.to_owned(),
                    message_id,
                    inline: inline.is_some(),
                    held,
                },
            );
            let idle = crate::plugin_host::registries::AgentHandle::status(agent.as_ref())
                == crate::plugin_host::registries::AgentStatusKind::Idle;
            if self.config.wakeup && idle {
                match self.config.max_consecutive_wakes {
                    None => true,
                    Some(budget) => {
                        let spent = state.wakes_of(&agent);
                        if *spent < budget {
                            *spent += 1.0;
                            true
                        } else {
                            false
                        }
                    }
                }
            } else {
                false
            }
        };
        // `followup` queues for the next turn and wakes; `inject` queues for the next step.
        let target = if wake { InboxTarget::NextTurn } else { InboxTarget::NextStep };
        let queued = queue_without_dispatch(&agent, &message, target);
        drop(delivery);
        match queued {
            Ok(()) => {
                agent.pump();
                if wake {
                    agent.wake();
                }
            }
            Err(error) => self.ctx.warn(format!("tool-jobs: completion notice failed: {error}")),
        }
    }

    fn on_job_event(&self, event: &Value) {
        let id = event["job"]["id"].as_str().unwrap_or_default().to_owned();
        match event["type"].as_str() {
            Some("removed") => {
                let mut state = self.state.lock().unwrap();
                state.killed_by_model.remove(&id);
                state.pending.remove(&id);
                state.read_settled.remove(&id);
            }
            Some("settled") => {
                {
                    let mut state = self.state.lock().unwrap();
                    if state.killed_by_model.remove(&id) || event["awaited"] == json!(true) {
                        return;
                    }
                    // A kill in flight decides this settlement once its outcome is known.
                    if let Some(window) = state.kills.get_mut(&id) {
                        window.held = Some(event.clone());
                        return;
                    }
                }
                self.release_settlement(event);
            }
            _ => {}
        }
    }

    /// Deliver a settlement no caller collected, unless a released read is about to carry it.
    fn release_settlement(&self, event: &Value) {
        {
            let mut state = self.state.lock().unwrap();
            let id = event["job"]["id"].as_str().unwrap_or_default().to_owned();
            if state.released_reads.contains_key(&id) {
                state.suppressed.insert(id, event.clone());
                return;
            }
        }
        self.deliver_settlement(event);
    }

    /// Open a kill window: a settlement published while `kill()` runs is held.
    fn begin_kill(&self, id: &str) {
        self.state.lock().unwrap().kills.entry(id.to_owned()).or_default().in_flight += 1;
    }

    /// Close one kill. Only an accepted model kill is the settlement's
    /// delivery (`if (result === 'requested') killedByModel.add(id)`); a held
    /// settlement of a refused, foreign, or failed kill goes on to its owner.
    fn end_kill(&self, id: &str, accepted: bool) {
        let held = {
            let mut state = self.state.lock().unwrap();
            let Some(window) = state.kills.get_mut(id) else {
                return;
            };
            window.in_flight -= 1;
            window.accepted |= accepted;
            if window.in_flight != 0 {
                return;
            }
            let window = state.kills.remove(id).expect("open kill window");
            match (window.held, window.accepted) {
                (Some(_), true) => None,
                (Some(held), false) => Some(held),
                (None, true) => {
                    state.killed_by_model.insert(id.to_owned());
                    None
                }
                (None, false) => None,
            }
        };
        if let Some(event) = held {
            self.release_settlement(&event);
        }
    }

    /// The pre/post-execute output limit of the named job (`visibleOutputLimit`).
    fn visible_output_limit(&self, name: &str, args: &Value, owner: &str) -> Option<u64> {
        if name != "job_output" && name != "job_kill" {
            return None;
        }
        let id = args["job_id"].as_str().filter(|id| !id.is_empty())?;
        self.jobs
            .list(Some(owner))
            .into_iter()
            .find(|job| job["id"] == id)
            .and_then(|job| output_limit(&job))
    }
}

/// The disposer of one released read (`endReleasedRead`).
struct ReleasedRead {
    shared: Arc<Shared>,
    id: String,
}

impl Drop for ReleasedRead {
    fn drop(&mut self) {
        let pending = {
            let mut state = self.shared.state.lock().unwrap();
            let Some(count) = state.released_reads.get_mut(&self.id) else {
                return;
            };
            *count -= 1;
            if *count != 0 {
                return;
            }
            state.released_reads.remove(&self.id);
            state.suppressed.remove(&self.id)
        };
        if let Some(event) = pending {
            self.shared.deliver_settlement(&event);
        }
    }
}

/// Whether the agent's next-step queue holds a user message.
fn user_input_pending(agent: &Agent) -> bool {
    agent.session().inbox().is_ok_and(|inbox| {
        inbox.queue(InboxTarget::NextStep).iter().any(|message| {
            serde_json::from_str::<Value>(message.json().get())
                .is_ok_and(|message| message["source"]["kind"] == "user")
        })
    })
}

#[derive(Clone, Copy)]
enum Tool {
    Output,
    List,
    Kill,
}

struct JobTool {
    shared: Arc<Shared>,
    tool: Tool,
}

const JOB_ID: &str = "Job id returned by the tool that started the background work.";

impl JobTool {
    fn params(&self) -> Vec<Param> {
        Self::params_of(self.tool)
    }

    fn params_of(tool: Tool) -> Vec<Param> {
        match tool {
            Tool::Output => vec![
                Param::new("job_id", ParamType::String, JOB_ID).required(),
                Param::new(
                    "wait",
                    ParamType::Boolean,
                    "Block until the job finishes or the timeout expires; a timed-out wait leaves the job running. Defaults to false.",
                ),
                Param::new(
                    "timeout_ms",
                    ParamType::Number,
                    "Max wait in milliseconds with wait: true. Defaults to and is capped by configuration.",
                ),
            ],
            Tool::List => vec![],
            Tool::Kill => vec![
                Param::new("job_id", ParamType::String, JOB_ID).required(),
                Param::new(
                    "reason",
                    ParamType::String,
                    "Optional short reason, recorded in the log and forwarded to the job.",
                ),
            ],
        }
    }

    fn definition(&self) -> ToolDefinition {
        let (name, description) = match self.tool {
            Tool::Output => ("job_output", "Read a background job: output since the previous read for stream jobs, or the result of a finished final-output job."),
            Tool::List => ("job_list", "List your background jobs (running and finished) with their ids, kinds, and statuses."),
            Tool::Kill => ("job_kill", "Request cancellation of a running background job."),
        };
        ToolDefinition {
            name: name.into(),
            description: description.into(),
            parameters: parameters_schema(&self.params()),
            defer_loading: false,
        }
    }

    async fn job_output(&self, args: &Value, call: &ToolInvocation) -> Result<ToolOutcome, ToolError> {
        let shared = &self.shared;
        let id = args["job_id"].as_str().unwrap_or_default().to_owned();
        validate_job_id(&id)?;
        if let Some(timeout) = args.get("timeout_ms").and_then(Value::as_f64) {
            if !timeout.is_finite() || timeout <= 0.0 {
                return Err(ToolError::args(&[format!(
                    "invalid timeout_ms: expected a positive number of milliseconds, got {}",
                    super::signal::json_number(timeout)
                )]));
            }
        }
        let owner = call.agent.id();
        let mut released: Option<ReleasedRead> = None;
        let mut released_by: Option<&'static str> = None;
        if args["wait"] == json!(true) {
            let (input, input_signal) = watch::channel(false);
            let input = Arc::new(input);
            let steer: Arc<Mutex<Option<ReleasedRead>>> = Arc::default();
            let check_input = {
                let shared = shared.clone();
                let input = input.clone();
                let steer = steer.clone();
                let id = id.clone();
                let owner = owner.clone();
                let waiting = call.agent.clone();
                Arc::new(move || {
                    let Some(agent) = live_agent(&shared.ctx, &owner).filter(|agent| is_instance(agent, &waiting)) else {
                        return;
                    };
                    if !user_input_pending(&agent) {
                        return;
                    }
                    let mut steer = steer.lock().unwrap();
                    if steer.is_none() {
                        *steer = Some(shared.begin_released_read(&id));
                    }
                    input.send_replace(true);
                })
            };
            // Subscribe before reading pending input; each parallel wait owns its listener.
            let listener: Arc<<AgentInboxInserted as crate::plugin_host::Event>::Listener> = {
                let check_input = check_input.clone();
                let waiting = call.agent.clone();
                Arc::new(move |subject: &AgentRef, _message: &Value| {
                    if same_agent(subject, &waiting) {
                        check_input();
                    }
                })
            };
            let subscription = shared.ctx.on::<AgentInboxInserted>(listener).ok();
            check_input();
            let cancellation = any_signal(call.signal.clone(), input_signal.clone());
            let timeout = args
                .get("timeout_ms")
                .and_then(Value::as_f64)
                .unwrap_or(shared.config.wait_timeout_ms)
                .min(shared.config.max_wait_timeout_ms);
            let waited = shared.jobs.wait(&id, timeout, Some(&owner), Some(cancellation)).await;
            if let Some(subscription) = subscription {
                subscription.dispose();
            }
            released = steer.lock().unwrap().take();
            if released.is_some() {
                released_by = Some("user steered");
            }
            if let Err(error) = waited {
                // The registry reports every abort as a cancellation; a wait
                // this tool's input released continues to the read. Only an
                // unclassified cancellation gains `ABORTED` once the caller
                // aborted (`JobTool::execute`); a coded failure is rethrown.
                if !*input_signal.borrow() {
                    return Err(error);
                }
                if *call.signal.borrow() {
                    return Err(ToolError::cancellation("wait aborted"));
                }
            }
        }
        // The snapshot and the acknowledgement of a pending notice are one step
        // under `delivery` (one synchronous turn in the original): a
        // settlement delivered after the snapshot keeps its notice.
        let delivery = shared.delivery.lock().unwrap();
        let read = shared.jobs.read(&id, Some(&owner))?;
        #[cfg(test)]
        read_hooks::run(&id, {
            let shared = shared.clone();
            Arc::new(move |event: &Value| shared.on_job_event(event))
        });
        let (mut body, mut job) = read_body(&read);
        let notice = {
            let mut state = shared.state.lock().unwrap();
            // A settlement withheld for this released read is reported by it
            // only when the read already saw the job settled; one that landed
            // after the read stays withheld, and the release delivers it.
            if released_by.is_some() && !matches!(job["status"].as_str(), Some("running" | "stopping")) {
                state.suppressed.remove(&id);
            }
            let notice = state.pending.remove(&id);
            // A finished job with no notice yet: this read is its delivery.
            if notice.is_none() && !matches!(job["status"].as_str(), Some("running" | "stopping")) {
                state.read_settled.insert(id.clone());
            }
            notice
        };
        let mut withdrawn = None;
        if let Some(notice) = notice {
            if let Some(agent) = live_agent(&shared.ctx, &notice.owner) {
                if agent.session().replace_inbox(&notice.message_id.as_str().into(), None).is_ok() {
                    withdrawn = Some(agent);
                }
            }
            body = format!("{}{body}", notice.held.unwrap_or_default());
        }
        drop(delivery);
        if let Some(agent) = withdrawn {
            agent.pump();
        }
        if let Some(by) = released_by {
            if matches!(job["status"].as_str(), Some("running" | "stopping")) {
                job["detail"] = match job["detail"].as_str() {
                    None => by.into(),
                    Some(detail) => format!("{detail}; {by}").into(),
                };
            }
        }
        drop(released);
        let shown = if body.is_empty() { "(no new output)" } else { body.as_str() };
        let separator = if shown.ends_with('\n') { "" } else { "\n" };
        let text = format!("{shown}{separator}{}", status_line(&job));
        Ok(text_outcome(text, None, json!({"text": body, "job": job})))
    }

    fn job_kill(&self, args: &Value, call: &ToolInvocation) -> Result<ToolOutcome, ToolError> {
        let id = args["job_id"].as_str().unwrap_or_default().to_owned();
        validate_job_id(&id)?;
        self.kill_as(&id, &call.agent.id(), args["reason"].as_str())
    }

    /// `job_kill` for the calling session `owner`.
    fn kill_as(&self, id: &str, owner: &str, reason: Option<&str>) -> Result<ToolOutcome, ToolError> {
        let shared = &self.shared;
        // `kill()` may publish the settlement before it returns; hold it until
        // the outcome says whether this was the model's accepted kill.
        shared.begin_kill(id);
        #[cfg(test)]
        read_hooks::run_before_kill(id, &|event| shared.on_job_event(event));
        let result = shared.jobs.kill(id, Some(owner), reason);
        shared.end_kill(id, matches!(result, Ok(Kill::Requested)));
        let result = result?;
        let job = public_job(&shared.jobs.get(id, Some(owner))?);
        let finished = result == Kill::AlreadyFinished;
        let text = if finished {
            format!("job {} had already finished {}", job["id"].as_str().unwrap_or_default(), status_line(&job))
        } else {
            format!("requested cancellation of job {}", job["id"].as_str().unwrap_or_default())
        };
        let outcome = if finished { "already-finished" } else { "cancellation-requested" };
        Ok(text_outcome(text, None, json!({"outcome": outcome, "job": job})))
    }

    fn job_list(&self, call: &ToolInvocation) -> ToolOutcome {
        let jobs: Vec<Value> = self
            .shared
            .jobs
            .list(Some(&call.agent.id()))
            .iter()
            .map(public_job)
            .collect();
        let text = if jobs.is_empty() {
            "(no background jobs)".to_owned()
        } else {
            jobs.iter()
                .map(|job| {
                    format!(
                        "{} [{}] {} — {}",
                        job["id"].as_str().unwrap_or_default(),
                        job["kind"].as_str().unwrap_or_default(),
                        job["status"].as_str().unwrap_or_default(),
                        job["label"].as_str().unwrap_or_default()
                    )
                })
                .collect::<Vec<_>>()
                .join("\n")
        };
        text_outcome(text, None, Value::Array(jobs))
    }

    async fn run(&self, call: &ToolInvocation) -> Result<ToolOutcome, ToolError> {
        let args = parse_arguments(&call.arguments);
        let violations = validate_args(&self.params(), &args);
        if !violations.is_empty() {
            return Err(ToolError::args(&violations));
        }
        match self.tool {
            Tool::Output => self.job_output(&args, call).await,
            Tool::List => Ok(self.job_list(call)),
            Tool::Kill => self.job_kill(&args, call),
        }
    }
}

/// The listener type `session/event` dispatches.
fn ctx_listener(
    listener: impl Fn(&AgentRef, &Value) + Send + Sync + 'static,
) -> Arc<<SessionEvent as crate::plugin_host::Event>::Listener> {
    Arc::new(listener)
}

/// `AbortSignal.any([exec.signal, input.signal])` over boolean signals.
fn any_signal(left: watch::Receiver<bool>, right: watch::Receiver<bool>) -> watch::Receiver<bool> {
    let (sender, receiver) = watch::channel(*left.borrow() || *right.borrow());
    if !*receiver.borrow() {
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move {
                let (mut left, mut right) = (left, right);
                tokio::select! {
                    _ = crate::plugin_host::registries::aborted(&mut left) => {}
                    _ = crate::plugin_host::registries::aborted(&mut right) => {}
                    _ = sender.closed() => return,
                }
                let _ = sender.send(true);
            });
        }
    }
    receiver
}

impl ToolHandler for JobTool {
    /// `ToolDefinition.output.schema`: the original's (recorded).
    fn output_schema(&self) -> Option<serde_json::Value> {
        crate::plugin_host::registries::tool_outputs::recorded_output_schema(match self.tool {
            Tool::Output => "job_output",
            Tool::List => "job_list",
            Tool::Kill => "job_kill",
        })
    }
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let tool = JobTool {
            shared: self.shared.clone(),
            tool: self.tool,
        };
        Box::pin(async move {
            tool.run(&call)
                .await
                .unwrap_or_else(|error| error.after_body(*call.signal.borrow()).outcome())
        })
    }

    /// `finalizeJobContent`: every settled outcome of this tool, failures and
    /// pre-dispatch results included, is bounded by the producer's limit.
    fn finalize_content(&self, exec: &ToolExecution, outcome: &ToolOutcome) -> Option<Vec<Value>> {
        let owner = exec.agent.as_ref().map(|agent| agent.id()).unwrap_or_default();
        let stored = self
            .shared
            .state
            .lock()
            .unwrap()
            .output_limits
            .remove(&(owner.clone(), exec.call_id.clone()));
        let args = parse_arguments(&exec.arguments);
        let max_bytes = stored.or_else(|| self.shared.visible_output_limit(&exec.name, &args, &owner))?;
        if exec.name == "job_output" && !outcome.is_error {
            // This definition owns the canonical value: keep its output/status
            // split only while policy left the default rendering intact.
            if let Some(value) = &outcome.value {
                let text = value["text"].as_str().unwrap_or_default();
                let body = if text.is_empty() { "(no new output)" } else { text };
                let content = body.strip_suffix('\n').unwrap_or(body);
                let suffix = format!("\n{}", status_line(&value["job"]));
                if single_text(outcome).as_deref() == Some(format!("{content}{suffix}").as_str()) {
                    let bounded = fit_with_suffix(content, &suffix, Some(max_bytes), "\n[output truncated]");
                    return Some(vec![json!({"type": "text", "text": bounded})]);
                }
            }
        }
        // `boundSingleText`.
        let text = single_text(outcome)?;
        Some(vec![json!({"type": "text", "text": fit_with_suffix(&text, "", Some(max_bytes), "\n[result truncated]")})])
    }
}

struct ToolJobs;

impl Plugin for ToolJobs {
    fn name(&self) -> &str {
        PACKAGE
    }
    fn inject(&self) -> Inject {
        Inject::required(&["tools", "jobs", "systemPrompt"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let config = ToolJobsConfig::from_value(&config)?;
        let jobs = ctx.get::<JobsService>("jobs").ok_or("the jobs service is unavailable")?;
        let tools = ctx.get::<Tools>("tools").ok_or("the tools service is unavailable")?;
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("the systemPrompt service is unavailable")?;
        let shared = Arc::new(Shared {
            ctx: ctx.clone(),
            jobs: jobs.clone(),
            config,
            state: Mutex::default(),
            delivery: Mutex::default(),
        });
        if shared.config.wakeup && shared.config.max_consecutive_wakes.is_some() {
            // Claiming is where human input enters a step; this plugin's own
            // notices never refill the budget they spent.
            let weak = Arc::downgrade(&shared);
            ctx.on::<AgentInboxClaimed>(Arc::new(move |agent: &AgentRef, message: &Value, _turn: u64| {
                let Some(shared) = weak.upgrade() else {
                    return;
                };
                if message["source"]["kind"] == "user" {
                    shared.state.lock().unwrap().reset_wakes(agent);
                }
            }))?;
        }
        {
            let weak = Arc::downgrade(&shared);
            ctx.on::<SessionEvent>(ctx_listener(move |agent: &AgentRef, event: &Value| {
                let Some(shared) = weak.upgrade() else {
                    return;
                };
                if event["type"] != "user/message" {
                    return;
                }
                let source = &event["data"]["source"]["kind"];
                let mut state = shared.state.lock().unwrap();
                if source != "tool-jobs" {
                    return;
                }
                let id = event["data"]["id"].as_str().unwrap_or_default().to_owned();
                let owner = agent.id();
                state.pending.retain(|_, notice| {
                    !(notice.message_id == id
                        && notice.owner == owner
                        && (notice.inline || notice.held.is_none()))
                });
            }))?;
        }
        let controller = jobs.attach_controller(ctx);
        ctx.effect(move || drop(controller))?;
        prompt.section(
            ctx,
            PromptSection {
                name: "tool:jobs".into(),
                order: crate::plugins::core::section_order("TOOL_JOBS")?,
                text: Text::Static("Track every background job id you start. You are notified in-session when a job finishes — do not busy-poll or sleep on one; keep working on independent steps and do not duplicate a running job's work. Before giving a final answer, collect every still-relevant job with job_output (set wait: true only when you are genuinely blocked on it), and job_kill jobs that stopped mattering.".into()),
                interpolate: false,
            },
        )?;
        let subscription = {
            let shared = Arc::downgrade(&shared);
            jobs.subscribe(ctx, move |event| {
                let Some(shared) = shared.upgrade() else {
                    return;
                };
                if let Ok(event) = serde_json::to_value(event) {
                    shared.on_job_event(&event);
                }
            })
        };
        let keep = shared.clone();
        ctx.effect(move || {
            drop(subscription);
            drop(keep);
        })?;
        // `outputLimits`: the limit visible before the body runs (a kill may
        // remove the job before the result is finalized).
        {
            let shared = Arc::downgrade(&shared);
            ctx.on_prepend::<ToolsPreExecute>(Arc::new(move |exec: Arc<ToolExecution>, next| {
                if let Some(shared) = shared.upgrade() {
                    let owner = exec.agent.as_ref().map(|agent| agent.id()).unwrap_or_default();
                    let args = parse_arguments(&exec.arguments);
                    if let Some(limit) = shared.visible_output_limit(&exec.name, &args, &owner) {
                        shared.state.lock().unwrap().output_limits.insert((owner, exec.call_id.clone()), limit);
                    }
                }
                next()
            }))?;
        }
        for tool in [Tool::Output, Tool::List, Tool::Kill] {
            let tool = Arc::new(JobTool {
                shared: shared.clone(),
                tool,
            });
            tools.register(ctx, tool.definition(), Some(tool))?;
        }
        Ok(())
    }
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == PACKAGE).then(|| Arc::new(ToolJobs) as Arc<dyn Plugin>)
}

/// Test seam: a registry that publishes a settlement while `job_output`'s
/// read is in flight. A hook registered for a job id runs once, right after
/// that read, with the plugin's own event entry point.
#[cfg(test)]
pub(super) mod read_hooks {
    use serde_json::Value;
    use std::sync::Mutex;

    pub(in crate::plugins::shell) type Hook = Box<dyn FnOnce(&dyn Fn(&Value)) + Send>;

    /// Publishes a job event to the tool's subscription, from any thread.
    pub(in crate::plugins::shell) type Publish = std::sync::Arc<dyn Fn(&Value) + Send + Sync>;
    pub(in crate::plugins::shell) type AfterRead = Box<dyn FnOnce(Publish) + Send>;
    static HOOKS: Mutex<Vec<(String, AfterRead)>> = Mutex::new(Vec::new());

    /// Run `hook` once inside `job_output` of `id`, right after its snapshot read.
    pub(in crate::plugins::shell) fn after_read(id: &str, hook: AfterRead) {
        HOOKS.lock().unwrap().push((id.to_owned(), hook));
    }

    pub(super) fn run(id: &str, publish: Publish) {
        let hook = {
            let mut hooks = HOOKS.lock().unwrap();
            hooks.iter().position(|(known, _)| known == id).map(|index| hooks.remove(index).1)
        };
        if let Some(hook) = hook {
            hook(publish);
        }
    }

    /// Publish `event` as a producer settling right after the read would:
    /// on the runtime thread (thread policy), in a task that runs once the
    /// read yields. Await the returned handle to wait for it.
    pub(in crate::plugins::shell) fn publish_after(publish: Publish, event: Value) -> tokio::task::JoinHandle<()> {
        tokio::spawn(async move { publish(&event) })
    }

    static BEFORE_KILL: Mutex<Vec<(String, Hook)>> = Mutex::new(Vec::new());

    /// Run `hook` once inside `job_kill` of `id`, right before the registry's `kill()`.
    pub(in crate::plugins::shell) fn before_kill(id: &str, hook: Hook) {
        BEFORE_KILL.lock().unwrap().push((id.to_owned(), hook));
    }

    pub(super) fn run_before_kill(id: &str, publish: &dyn Fn(&Value)) {
        take(&BEFORE_KILL, id, publish);
    }

    fn take(hooks: &Mutex<Vec<(String, Hook)>>, id: &str, publish: &dyn Fn(&Value)) {
        let hook = {
            let mut hooks = hooks.lock().unwrap();
            hooks.iter().position(|(known, _)| known == id).map(|index| hooks.remove(index).1)
        };
        if let Some(hook) = hook {
            hook(publish);
        }
    }
}

#[cfg(test)]
mod tests {
    // packages/jobs/tool-jobs/tests (render and notice shapes)
    use super::*;

    fn view(status: &str, detail: Option<&str>) -> Value {
        let mut job = json!({
            "id": "bash-1", "kind": "bash", "label": "sleep 1", "status": status,
            "startedAt": 10, "output": {"total": 0, "earliest": 0},
        });
        if let Some(detail) = detail {
            job["detail"] = detail.into();
        }
        job
    }

    #[test]
    fn renders_public_jobs_and_status_lines() {
        let job = public_job(&view("completed", Some("exit code: 0")));
        assert_eq!(
            job,
            json!({"id": "bash-1", "kind": "bash", "label": "sleep 1", "status": "completed", "detail": "exit code: 0", "startedAt": 10})
        );
        assert_eq!(status_line(&job), "[status: completed, exit code: 0]");
        assert_eq!(status_line(&public_job(&view("running", None))), "[status: running]");
    }

    #[test]
    fn merges_model_deltas_and_flags_gaps() {
        let chunks = [
            json!({"at": 0, "text": "a", "channel": "stdout"}),
            json!({"at": 1, "text": "log", "channel": "log"}),
            json!({"at": 4, "text": "e\n", "channel": "stderr"}),
        ];
        assert_eq!(render_model_delta(&chunks, false, &[]), "a\n[stderr]\ne\n");
        assert_eq!(
            render_model_delta(&chunks, true, &["/s".into()]),
            "a\n[stderr]\ne\n[some output was dropped from memory; full output: /s]"
        );
        let gap = [json!({"at": 9, "text": "z", "gapBefore": true})];
        assert_eq!(
            render_model_delta(&gap, false, &[]),
            "z\n[some output was dropped from memory; full output: (unavailable)]"
        );
    }

    #[test]
    fn completion_notices_inline_small_output_and_fit_limits() {
        let job = view("completed", Some("exit code: 0"));
        assert_eq!(
            inline_completion_notice(&job, "hi\n", 2048).unwrap(),
            "background job bash-1 (bash: sleep 1) finished [status: completed, exit code: 0]. Output:\nhi"
        );
        assert_eq!(
            inline_completion_notice(&job, "", 2048).unwrap(),
            "background job bash-1 (bash: sleep 1) finished [status: completed, exit code: 0]. No new output."
        );
        assert!(inline_completion_notice(&job, "hi", 10).is_none());
        assert_eq!(
            fit_completion_notice(&job),
            "background job bash-1 (bash: sleep 1) finished [status: completed, exit code: 0]. Read its output with job_output."
        );
        let mut limited = job.clone();
        limited["outputLimitBytes"] = 40.into();
        assert_eq!(fit_completion_notice(&limited), "background job bash-1\nDone; job_output.");
        let mut multi = job;
        multi["label"] = "  first\nsecond".into();
        assert!(fit_completion_notice(&multi).contains("(bash: first…)"));
    }

    #[test]
    fn bounds_summaries_and_suffixed_content() {
        assert_eq!(bound_context_summary(&"x".repeat(120)), "x".repeat(120));
        assert_eq!(bound_context_summary(&"x".repeat(121)), format!("{}…", "x".repeat(119)));
        assert_eq!(fit_with_suffix("abcdef", "\n[s]", Some(100), "\n[o]"), "abcdef\n[s]");
        assert_eq!(fit_with_suffix("abcdefghij", "\n[s]", Some(12), "\n[o]"), "ghij\n[o]\n[s]");
    }

    #[test]
    fn rejects_inconsistent_configuration() {
        assert_eq!(
            ToolJobsConfig::from_value(&json!({"waitTimeoutMs": 10, "maxWaitTimeoutMs": 5})).unwrap_err(),
            "tool-jobs: waitTimeoutMs (10) exceeds maxWaitTimeoutMs (5)"
        );
        assert_eq!(
            ToolJobsConfig::from_value(&json!({"maxConsecutiveWakes": 1.5})).unwrap_err(),
            "tool-jobs: maxConsecutiveWakes (1.5) must be a whole number of turns"
        );
        let config = ToolJobsConfig::from_value(&Value::Null).unwrap();
        assert!(config.wakeup && config.inline_output_bytes == 2048 && config.wait_timeout_ms == 30_000.0);
    }

    #[test]
    fn advertises_the_captured_definitions() {
        let catalog = &crate::plugins::captured::CATALOG["tools"];
        for (tool, name) in [(Tool::Output, "job_output"), (Tool::List, "job_list"), (Tool::Kill, "job_kill")] {
            let params = JobTool::params_of(tool);
            assert_eq!(parameters_schema(&params), catalog[name]["parameters"], "{name}");
        }
    }
}

#[cfg(all(test, unix))]
mod flow_tests {
    // packages/jobs/tool-jobs/tests/tool-jobs.spec.ts, the read/list/kill cases
    use super::*;
    use crate::plugins::shell::tool_bash::flow_tests::harness;
    use std::time::Duration;

    fn tool(jobs: Arc<JobsService>, kind: Tool) -> JobTool {
        JobTool {
            shared: Arc::new(Shared {
                ctx: crate::plugins::shell::tool_bash::flow_tests::root(),
                jobs,
                config: ToolJobsConfig::from_value(&Value::Null).unwrap(),
                state: Mutex::default(),
                delivery: Mutex::default(),
            }),
            tool: kind,
        }
    }

    fn text_of(outcome: &ToolOutcome) -> String {
        outcome.content[0]["text"].as_str().unwrap_or_default().to_owned()
    }

    #[tokio::test]
    async fn reads_lists_and_kills_background_jobs() {
        let h = harness(true, true);
        h.call(json!({"command": "echo bg-ok", "description": "d", "run_in_background": true})).await;
        let id = h.jobs.list(Some("s-1"))[0]["id"].as_str().unwrap().to_owned();
        h.until_status(&id, "completed").await;
        let read = || {
            let mut call = h.call_with(json!({"job_id": id}), crate::plugin_host::registries::never());
            call.name = "job_output".into();
            call
        };
        let output = tool(h.jobs.clone(), Tool::Output).execute(read()).await;
        assert_eq!(text_of(&output), "bg-ok\n[status: completed, exit code: 0]");
        // The canonical values: `{ text, job }`, public jobs, `{ outcome, job }`.
        let value = output.value.clone().expect("a value");
        assert_eq!((value["text"].clone(), value["job"]["id"].clone()), (json!("bg-ok\n"), json!(id)));
        assert_eq!(value["job"]["detail"], "exit code: 0");
        let again = tool(h.jobs.clone(), Tool::Output).execute(read()).await;
        assert_eq!(text_of(&again), "(no new output)\n[status: completed, exit code: 0]");

        let mut list = h.call_with(json!({}), crate::plugin_host::registries::never());
        list.name = "job_list".into();
        let listed = tool(h.jobs.clone(), Tool::List).execute(list).await;
        assert_eq!(text_of(&listed), format!("{id} [bash] completed — echo bg-ok"));
        assert_eq!(listed.value.as_ref().and_then(|jobs| jobs.as_array()).map(Vec::len), Some(1));
        assert_eq!(listed.value.as_ref().unwrap()[0]["status"], "completed");

        let mut kill = h.call_with(json!({"job_id": id}), crate::plugin_host::registries::never());
        kill.name = "job_kill".into();
        let killed = tool(h.jobs.clone(), Tool::Kill).execute(kill).await;
        assert_eq!(text_of(&killed), format!("job {id} had already finished [status: completed, exit code: 0]"));
        assert_eq!(killed.value.as_ref().unwrap()["outcome"], "already-finished");
        assert_eq!(killed.value.as_ref().unwrap()["job"]["id"], json!(id));
    }

    #[tokio::test]
    async fn waits_time_out_leaving_the_job_running_and_kills_are_requested() {
        let h = harness(true, true);
        h.call(json!({"command": "echo first; sleep 30", "description": "d", "run_in_background": true})).await;
        let id = h.jobs.list(Some("s-1"))[0]["id"].as_str().unwrap().to_owned();
        tokio::time::sleep(Duration::from_millis(300)).await;
        let mut call = h.call_with(json!({"job_id": id, "wait": true, "timeout_ms": 100}), crate::plugin_host::registries::never());
        call.name = "job_output".into();
        let output = tool(h.jobs.clone(), Tool::Output).execute(call).await;
        assert_eq!(text_of(&output), "first\n[status: running]");
        let mut kill = h.call_with(json!({"job_id": id, "reason": "done"}), crate::plugin_host::registries::never());
        kill.name = "job_kill".into();
        let killed = tool(h.jobs.clone(), Tool::Kill).execute(kill).await;
        assert_eq!(text_of(&killed), format!("requested cancellation of job {id}"));
        h.until_status(&id, "killed").await;
        assert_eq!(h.jobs.get(&id, Some("s-1")).unwrap()["detail"], "signal: SIGTERM; done");
    }

    #[tokio::test]
    async fn validates_job_ids_and_timeouts() {
        let h = harness(true, true);
        let mut call = h.call_with(json!({"job_id": ""}), crate::plugin_host::registries::never());
        call.name = "job_output".into();
        let output = tool(h.jobs.clone(), Tool::Output).execute(call).await;
        assert_eq!(text_of(&output), "Error: invalid arguments: invalid job_id: expected a non-empty string, got \"\"");
        let mut call = h.call_with(json!({"job_id": "x", "timeout_ms": -1}), crate::plugin_host::registries::never());
        call.name = "job_output".into();
        let output = tool(h.jobs.clone(), Tool::Output).execute(call).await;
        assert_eq!(
            text_of(&output),
            "Error: invalid arguments: invalid timeout_ms: expected a positive number of milliseconds, got -1"
        );
        let mut call = h.call_with(json!({"job_id": "bash-missing"}), crate::plugin_host::registries::never());
        call.name = "job_output".into();
        let output = tool(h.jobs.clone(), Tool::Output).execute(call).await;
        assert_eq!(text_of(&output), "Error: unknown job bash-missing");
    }

    fn settled_event(id: &str) -> Value {
        json!({
            "type": "settled",
            "job": {"id": id, "owner": "s-1", "kind": "bash", "label": "sleep",
                    "status": "killed", "output": {"total": 0, "earliest": 0}},
        })
    }

    /// A pending job owned by s-1 whose cancel hook runs `cancel` with the
    /// kill tool's own event entry point; finish it with the returned sender.
    fn pending_job(
        h: &crate::plugins::shell::tool_bash::flow_tests::Harness,
        kill_tool: &JobTool,
        cancel: impl Fn(&Shared, &str) -> Result<(), crate::wire::WireText> + Send + Sync + 'static,
    ) -> (String, tokio::sync::oneshot::Sender<()>) {
        use crate::local_jobs::{Hooks, JobRequest, Outcome, TerminalStatus};
        use crate::plugins::shell::jobs::wire;
        let shared = Arc::downgrade(&kill_tool.shared);
        let job_id: Arc<Mutex<String>> = Arc::default();
        let (finish, finished) = tokio::sync::oneshot::channel::<()>();
        let id = {
            let job_id = job_id.clone();
            let request = JobRequest {
                kind: wire("bash"),
                label: wire("sleep"),
                owner: Some(wire("s-1")),
                tool_call: None,
                output_limit_bytes: None,
            };
            h.jobs
                .start(request, vec![], move |_producer| {
                    Ok(Hooks {
                        cancel: Arc::new(move |_reason| match shared.upgrade() {
                            Some(shared) => cancel(&shared, &job_id.lock().unwrap()),
                            None => Ok(()),
                        }),
                        done: async move {
                            let _ = finished.await;
                            Ok(Outcome { status: TerminalStatus::Killed, detail: None, exit_code: None, result: None })
                        },
                    })
                })
                .unwrap()
        };
        *job_id.lock().unwrap() = id.clone();
        (id, finish)
    }

    fn delivered(tool: &JobTool) -> Vec<String> {
        tool.shared.state.lock().unwrap().delivered.clone()
    }

    /// shell4: a consuming read that already reported the job finished is its
    /// delivery; the settlement reaching delivery after it queues no notice.
    #[tokio::test]
    async fn a_read_that_saw_the_job_finished_is_its_delivery() {
        let h = harness(true, true);
        h.call(json!({"command": "echo done-early", "description": "d", "run_in_background": true})).await;
        let id = h.jobs.list(Some("s-1"))[0]["id"].as_str().unwrap().to_owned();
        h.until_status(&id, "completed").await;
        let reader = tool(h.jobs.clone(), Tool::Output);
        let mut call = h.call_with(json!({"job_id": id}), crate::plugin_host::registries::never());
        call.name = "job_output".into();
        let output = reader.execute(call).await;
        assert_eq!(text_of(&output), "done-early\n[status: completed, exit code: 0]");
        reader.shared.on_job_event(&settled_event(&id));
        assert!(delivered(&reader).is_empty(), "the read already delivered the completion");
    }

    /// shell5: a `job_output` wait the caller aborts fails as an `AbortError`
    /// with code `ABORTED` (the pipeline's stamp), keeping the thrown message.
    #[tokio::test]
    async fn a_caller_aborted_wait_is_an_abort_error() {
        let h = harness(true, true);
        h.call(json!({"command": "sleep 30", "description": "d", "run_in_background": true})).await;
        let id = h.jobs.list(Some("s-1"))[0]["id"].as_str().unwrap().to_owned();
        let (abort, signal) = tokio::sync::watch::channel(false);
        let mut call = h.call_with(json!({"job_id": id, "wait": true, "timeout_ms": 10_000}), signal);
        call.name = "job_output".into();
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_millis(150)).await;
            abort.send_replace(true);
            std::mem::forget(abort);
        });
        let output = tool(h.jobs.clone(), Tool::Output).execute(call).await;
        assert!(output.is_error, "{}", text_of(&output));
        let info = output.error.clone().and_then(|failure| failure.info).expect("an identity");
        assert_eq!((info.name.as_str(), info.code.as_str()), ("AbortError", "ABORTED"));
        let mut kill = h.call_with(json!({"job_id": id}), crate::plugin_host::registries::never());
        kill.name = "job_kill".into();
        tool(h.jobs.clone(), Tool::Kill).execute(kill).await;
    }

    /// Grok shell6 should-fix: only an unclassified cancellation gains the
    /// pipeline's `ABORTED` stamp. A coded registry failure returned while
    /// the caller's signal is already aborted stays a `JobError`, as the
    /// original rethrows it and the pipeline keeps a harness error's identity.
    #[tokio::test]
    async fn a_coded_wait_failure_keeps_its_identity_after_the_caller_aborted() {
        let h = harness(true, true);
        let (abort, signal) = tokio::sync::watch::channel(true);
        let mut call = h.call_with(json!({"job_id": "job-missing", "wait": true, "timeout_ms": 1_000}), signal);
        call.name = "job_output".into();
        let output = tool(h.jobs.clone(), Tool::Output).execute(call).await;
        drop(abort);
        assert!(output.is_error, "{}", text_of(&output));
        let info = output.error.clone().and_then(|failure| failure.info).expect("an identity");
        assert_eq!((info.name.as_str(), info.code.as_str()), ("JobError", "JOB_NOT_FOUND"));
    }

    /// The registry's `waitAborted()` after a caller abort keeps its message
    /// under the stamp; without a caller abort it stays unclassified.
    #[test]
    fn a_wait_cancellation_is_stamped_only_after_the_caller_aborted() {
        let cancelled = ToolError::cancellation("wait aborted");
        let stamped = cancelled.clone().after_body(true);
        assert_eq!(stamped.message, "wait aborted");
        assert_eq!(stamped.info, Some(("AbortError".into(), "ABORTED".into())));
        assert_eq!(cancelled.clone().after_body(false).info, None);
        assert_eq!(ToolError::plain("boom").after_body(true).info, None);
        let coded = ToolError::harness("JobError", "JOB_NOT_FOUND", "no job");
        assert_eq!(coded.clone().after_body(true), coded);
    }

    fn quiet(tool: &JobTool, id: &str) -> bool {
        let state = tool.shared.state.lock().unwrap();
        !state.killed_by_model.contains(id) && !state.kills.contains_key(id)
    }

    /// Codex shell1 blocker 5 (`job_kill`): a producer may settle from inside
    /// cancellation, so the registry can publish the settlement before
    /// `kill()` returns. The model's accepted kill is that settlement's
    /// delivery: no notice, and no mark is left to eat a later settlement.
    #[tokio::test]
    async fn a_settlement_inside_an_accepted_model_kill_is_its_delivery() {
        let h = harness(true, true);
        let kill_tool = tool(h.jobs.clone(), Tool::Kill);
        let (id, finish) = pending_job(&h, &kill_tool, |shared, id| {
            shared.on_job_event(&settled_event(id));
            Ok(())
        });
        let mut kill = h.call_with(json!({"job_id": id}), crate::plugin_host::registries::never());
        kill.name = "job_kill".into();
        let killed = kill_tool.execute(kill).await;
        assert_eq!(text_of(&killed), format!("requested cancellation of job {id}"));
        assert!(delivered(&kill_tool).is_empty(), "the kill result is the delivery");
        assert!(quiet(&kill_tool, &id), "nothing left to swallow a later settlement");
        let _ = finish.send(());
    }

    /// Codex shell2 blocker 4: a natural settlement landing while a foreign
    /// session's kill is refused still reaches the owner.
    #[tokio::test]
    async fn a_refused_foreign_kill_does_not_swallow_the_owners_settlement() {
        let h = harness(true, true);
        let kill_tool = tool(h.jobs.clone(), Tool::Kill);
        let (id, finish) = pending_job(&h, &kill_tool, |_, _| Ok(()));
        read_hooks::before_kill(&id, Box::new({
            let id = id.clone();
            move |publish: &dyn Fn(&Value)| publish(&settled_event(&id))
        }));
        let refused = kill_tool.kill_as(&id, "s-2", None).err().expect("a foreign kill is refused");
        assert_eq!(refused.info.as_ref().map(|(_, code)| code.as_str()), Some("JOB_FOREIGN_SESSION"));
        assert_eq!(delivered(&kill_tool), [id.clone()], "the owner's notice goes out");
        assert!(quiet(&kill_tool, &id));
        let _ = finish.send(());
    }

    /// Codex shell2 blocker 4: a settlement published by a cancellation that
    /// then fails is not the model's delivery either.
    #[tokio::test]
    async fn a_failed_cancellation_does_not_swallow_the_settlement() {
        let h = harness(true, true);
        let kill_tool = tool(h.jobs.clone(), Tool::Kill);
        let (id, finish) = pending_job(&h, &kill_tool, |shared, id| {
            shared.on_job_event(&settled_event(id));
            Err(crate::plugins::shell::jobs::wire("cancel refused"))
        });
        let mut kill = h.call_with(json!({"job_id": id}), crate::plugin_host::registries::never());
        kill.name = "job_kill".into();
        let _ = kill_tool.execute(kill).await;
        assert_eq!(delivered(&kill_tool), [id.clone()]);
        assert!(quiet(&kill_tool, &id));
        let _ = finish.send(());
    }
}
