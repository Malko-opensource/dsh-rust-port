# Open host API asks for the spine (collected by the integrator)

Ordered by how many workers need each. Source: Codex reviews in integrator/reviews/ and the worker plans.

1. Receiver-scoped dispatch: agent/error, agent/inbox/*, session/event and approval listeners, with the agent as receiver. Needed by: subagent, permissions, shell.
2. Mount/agent scope identity with ancestry, equivalent to the original's scopeOf(ctx) / scopeOf(owner.ctx). Needed by: shell (job controllers and completion subscriptions), subagent (agent-scoped tools and systemPrompt).
3. Awaited per-agent cleanup BEFORE Session detachment. AgentDisposed fires after the writer closes, which is too late. Needed by: shell (LiveJobOwner::dispose), subagent.
4. ToolOutcome.error {name, code, info} and ToolOutcome.value (the structured result), carried through the tool pipeline; harness error identity preserved on the preparation path. Needed by: shell, and the SDK specs.
5. tools/pre-execute and ToolDefinition.finalizeContent. Needed by: shell (output limits), subagent (guard/restrict).
6. A reason-bearing invocation signal: the "parent" cancellation cause surviving into turn/end; pre-dispatch abort text "Error: tool call aborted before dispatch" plus a code. Needed by: shell, subagent, SDK server.
7. Agents::create_with / resume_with with a child fiber (receiver = id) and setup, plus the AgentHandle additions (followup, steer, cancel, when_idle, run_maintenance, model select, seq, flush). Needed by: subagent. Full list: subagent-host-apis.md §2.A–D.
8. SessionPersistence::stat / read_events. Needed by: subagent.
Already asked earlier: WorkingDirectoryRead (landed), Agents::list, start_source, SDK hooks A–D, fallible TextProvider.
9. agent/request-error event, so compaction overflow recovery and the image-offload request-error hook can run. Needed by: agentflow. Also agent/error, agent/disposed listeners, agent.cancel, runMaintenance (agentflow known differences 4, 5, 15, 16).
10. Commands input.hint; system prompt section retirement/replacement. Needed by: agentflow, shell.
11. runMaintenance: an admission lease that blocks new turns through flush, integrated with wake, turn admission and disposal, plus serialized session check-then-append (or an append-if-revision API) so maintenance validation and write are atomic. Needed by: agentflow (compaction, pruner), subagent. HIGH: Codex calls the current idle-check approach a blocker.
12. Full agent/request-error dispatch: the live loop must dispatch the provider failure with all fields (e.g. offloadImages) and honour a Retry decision (agent_loop.rs:537). Needed by: agentflow.
13. Tool-invocation initiator set at the host driver boundary. Needed by: agentflow tool-goal authority.
14. llm.imageRequestPricing and llm.fileRequestText. Needed by: agentflow token-meter.

## From sdk-server (2026-12-12): agent_loop.rs hooks
15. (HIGH, correctness) Agent::dispose sets only `shutdown`. Tool execute (run_step `self.caller.subscribe()`), AgentTurnStopping listeners, PreStep.signal and GenerateOptions.signal watch only `caller`, so dispose never aborts them. Fix: in Agent::dispose call `self.caller.send_replace(true)` before `when_idle()`, or give those callbacks a merged receiver. Ties to ask 6 (reason-bearing signal).
16. (HIGH, race) drive(): the old driver sets `*running=false; break;` and then calls set_status("idle") and idle.send_replace(true) outside the lock, so a status listener calling wake() has its idle=false overwritten. Fix: inside the running lock set `*running=false; self.idle.send_replace(true);`, then drop the lock and call set_status("idle"). Or use a driver generation counter.
17. `Agents::dispose(&self, id) -> Result<(), String>`: dispose one agent and emit agent/disposed (the SDK shutdown uses it per record).
18. `Agent::seq() -> u64`: the next sequence, i.e. the number of committed events.
19. Later: agents.create/resume taking agentOptions (reasoningEffort, maxTokens); Llm::resolve_call_config for initialize's route validation.

## From core-context (2026-12-12)
20. `tools/post-execute` waterfall in Tools::execute: ToolExecution {agent, parent, name, call_id, arguments, signal}; PostToolDecision Accept{content?, value?, additional_contexts} | Block{feedback, info?, additional_contexts}; the listener receives (exec, outcome, next). Overlaps with ask 5 (pre-execute/finalizeContent); design them together. spill-policy needs it; fs search spill and shell spill would move there too.
21. A `tools/result` event emitted after each tool/result append, Fn(&ToolExecution, &ToolOutcome). agent-instructions uses it to refresh nested AGENTS.md.
22. `agents.turnBoundaryOf(session)`, if the original's Agents service has it. core-context derives it from Session events for now.

## From core-mcp (2026-12-12)
23. (HIGH) Async activation. Cordis apply is async in the original: the fiber stays Loading until it resolves, and a failure rolls back. The Rust Plugin::apply is sync (fiber.rs:38, activate at :232). Proposed: `Context::defer_activation(fut: BoxFuture<'static, Result<(), String>>)`; the fiber stays Loading until it resolves, and Err → Failed plus unload. MCP needs it (first connect and tool discovery, failOnStartupError); others likely do too (skill-filesystem, agent-instructions). For now MCP blocks apply on a channel, bounded by startupTimeoutMs.
24. Agent-scoped tool registration (the original's createScope(ctx, agent)): a tool visible to one agent only. MCP on-demand loading and mcp-resources per-agent layers need it. Related to ask 2 (scope identity).

## From session-host (2026-12-12)
25. (low) ProjectionDefinition::apply -> Result<(), String>. The original throws on an invalid inbox splice; the session-host adapter currently carries the failure in the state.

## From subagent (2026-12-12)
26. (HIGH) One live session store. plugins/session_persistence_jsonl.rs SessionPersistence holds its OWN LiveSqliteSessions, not the Arc<LiveSqliteSessions> that LiveAgents holds. Agents::create/resume (agent_loop.rs) never call LiveAgents::enter, and enter rejects writers another store owns. So no spine-created agent (root or child) gets the SessionSignals accumulator, and session/follow assistantStream yields no frames. Fix: share one Arc<LiveSqliteSessions> between SessionPersistence and LiveAgents, and bind every agents.create/create_with/resume/resume_with agent there (LiveAgents::enter or an equivalent hook).

## Spine reply (2026-12-12): accepted, order (a)→(h)
(a) spine1 work: 1, 3, 6 (CancelCause), 15–18, request-error/Retry (9, 12)
(b) 26: one LiveSqliteSessions
(c) 11: runMaintenance admission lease + append_if_seq
(d) 4/5/20/21: one tool pipeline: pre-execute → handler → finalizeContent → post-execute → tools/result; ToolOutcome.error{name,code,info}, value
(e) 7 create_with/resume_with + A.4 handle methods, then 2/24
(f) 23: Context::defer_activation (apply stays sync)
(g) 8 and E (sessionQuery is owned by the spine)
(h) 22, 25, then 10/13/14/19
G: RemoteError moves to plugin_host (canonical {code, message, details}).
Finding: system_prompt never writes state:'retired' sections; tracked under ask 10.
After (a): tell sdk-server (server.rs) and permissions (sandbox_policy.rs) to switch to working_directory(ctx).

## From Codex sdk1 (2026-12-12)
27. (HIGH) Resume must repair an interrupted turn at resume/setup time, not on the next drive (agent_loop.rs:824). The original resume.spec.ts:325 inspects the repaired turn/end immediately after resume.
28. Failed AgentCreated setup must roll back the host registration and the writer (agent_loop.rs:816). Today a retry sees an existing agent; the original tests a successful retry (server.spec.ts:1433).
17 clarification: disposal must be identity-safe (dispose this handle, not whatever agent holds the id now).

## From web (2026-12-12)
29. Per agent: the current model provider (agent.model.current().provider) and the latest request-context provider (session.requestContext().provider). web readiness needs it.
(A: web needs per-agent tool visibility, i.e. ask 24. B: timeoutMs is part of (d). E: currentInitiator is ask 13.)

## From sdk-server (2026-12-12)
30. (HIGH) An Invocation context equivalent to AsyncLocalStorage. plugin_host::Invocation is an opaque id in a task-local with current(), scope(id, fut) and spawn(fut), where spawn captures and re-scopes. Commands::execute runs each handler under a fresh Invocation; Agent::wake spawns drive() through Invocation::spawn. Session append and append_inbox capture Invocation::current() with the pending notice, and pump() runs each listener inside Invocation::scope(captured), so listeners see the appender's identity, not the pumper's. Commands::execute returns or accepts the invocation id. Needed for SDK query ownership (sdk1 blocker 3). Related to ask 13 (initiator).

## From permissions (2026-12-12): correctness bug
31. (HIGH, bug) Observed::fold (agent_loop.rs:709/716-717) reads the inbox splice `start`, `removedCount` and `turn` with as_u64(), but the session writer stores them as f64 (0.0/1.0). So removedCount is always 0 (claimed and cancelled messages are never removed from the mirror), AgentInboxClaimed and Discarded are never emitted for real claims, and a non-zero start reads as 0, reordering the queue. Fix: accept integral floats (the JS-number semantics; permissions has a js_count helper). Add a test over events written by Agent::inject and a real claim.
Open question for the spine: on resume, are restored interrupted claims re-queued through a committed splice, or only in memory (session_inbox::unqueued_claims)?

## From Codex perm2 (2026-12-12)
32. (HIGH, security) SessionProjections initializes projections with inherited_event_count = 0 (registries/projections.rs:143), so a fork's projection treats inherited events as its own. user-questions then lets a fork answer its parent's continued question. Pass the real inherited count from the session header (the session-host's replay_snapshot already does this for its native units).
33. Steering parity: Agent inject+wake has no post-abort rule. Upstream chooses next-turn for waking input received during an already-aborted activity and latches the wake (agent.ts:168). Expose a `steer(message)` with the original semantics.

## From Codex agentflow2 (2026-12-12)
34. (HIGH) Async unload effects: fiber.rs:264 starts the async disposer and removes the plugin's listeners and hooks at once. The original keeps them (e.g. the goal-round driver's pre-step hook) until the disposer settles (goal-round-driver index.ts:461). A queued round reaching pre-step during the drain bypasses the stale-reservation check. Remove a plugin's listeners and hooks only after its async unload effects settle.
35. agent.cancel({keepInbox: true}): the goal-round driver cancels the running turn on a host-initiated pause (index.ts:302) and the parent cancel on unload. Expose a cancel that keeps queued inbox items.
36. Commands registry: commands.rs:227/281 clones the definition before publishing command/run, so a handler can start after its plugin's unload drain observed zero in flight. Either count dispatch from the clone, or refuse a handler whose registration was removed before it started.

## From Codex fs2 (2026-12-12)
4 (raised to HIGH, integration blocker for fs): ToolFailure::outcome (tools.rs:218) drops the error's name and code, so persisted tool/result loses FsError/FS_NOT_FOUND, SandboxError and ToolTimeoutError/TOOL_TIMEOUT. The pinned patch and timeout contracts require them.
37. Tool timeout policy: there's no timeoutMs on ToolDefinition and no tools/execute wrapper, so fs runs its own deadline inside the handler (and keeps it even when timeout-policy isn't composed). Provide the wrapper point so guard/timeout-policy can be ported as a plugin, with deadline() rejecting budgets above 2^31-1 before dispatch.

## From Codex ctx1 (2026-12-12)
38. Scope keys: the preset/agent scope chain, so a registry (the skill registry, later others) can select layers by the viewing agent and key its cache by the scope chain. Without it every skill is global; sibling presets leak and collide, and nearer scopes lose precedence.
39. AgentHandle inbox API: list, replace and remove of queued items (agent-instructions reconciles its pending baseline: replace on change, remove on delete, clear pending copies when a step proceeds).
40. agents.list plus an agent-created hook with the systemPrompt service available (file-reference installs its prompt section on existing agents at activation and on agents whose systemPrompt arrives later). Overlaps 7; fold it in if 7 covers it.
41. ToolOutcome.value: overlaps 4 (the skill tool's structured {name, provider, resourceBase, content}).
42. A public skills/change host event and a JS service bridge with registry methods; or confirm that native-only is acceptable.

## From agentflow3 design (2026-12-12)
43. Session publication re-entry: Agent.observed.publishing is private and session-wide, so an append from another thread fails while one thread is publishing. The original refuses only nested (same call stack) appends (session index.ts:659). Record the publishing thread, refuse only same-thread appends (cross-thread appends wait or queue), and expose `Agent::publishing_on_current_thread()` so plugins can refuse a nested mutation from any host listener.

## From subagent tier 2 (2026-12-12)
44. Tool execution provenance: exec.parent / rootCallId on tool executions. Needed by: subagent wait_agent, shell root_call_id journaling, agentflow nested-call guard. Also next-step inbox message ids, so a tool can identify the items it inserted.
(Others already listed: create/resume with meta/seed/setup and AgentHandle additions = 7; steer = 33; runMaintenance = 11; persistence stat/read = 8; llm resolveCallConfig/isModelInCatalog = 19.)
45. Wire number form: serialize whole finite f64 values as integers (JS JSON.stringify: 2.0 → "2", -0 → "0"). Found by fs. Applied by the integrator at integration, with a full test run.

## From Codex perm4 (2026-12-12, integrator)
46. The registered interim working-directory provider (plugins/interim/session.rs:33) returns header.cwd and refuses `set`, so the sandbox root does not follow a working-directory move (permissions sandbox_policy.rs:391 asks the provider). Port the original's working-directory provider behaviour (set + change notification) so policy follows moves.
47. A named "sessionProjections" provider is missing from the production catalog; user_questions requires it.
48. (from fs, 2026-12-12) A WTF-16-capable carrier for tool content and meta: ToolOutcome.content is serde_json::Value, which cannot hold a lone UTF-16 surrogate, so split-surrogate text in model-facing content and persisted line metadata becomes U+FFFD where the original keeps the unit.
49. (from agentflow, 2026-12-12) Agent followup must reserve the agent (mark running) before publishing the inbox insert, as the original's followup does; today a close/unload between the two finds the agent idle and does not cancel the queued round. Together with ask 34 (driver unload fence) this un-ignores driver_unload_cancels_a_queued_round.
50. (from sdk-server, 2026-12-12) Receiver-scoped command lookup: the SDK server resolves commands through the global commands.list(); the original resolves them in the caller's scope. Related to asks 2/24.

## Spine landed, 2026-12-12 (replacement spine worker)
### spine2 rework (Codex spine2 blockers 1-7): in shared since 2026-12-12, Codex spine3 reviewed
- Shared teardown per agent; detach last; in-flight create/resume tracking; created-listener panic rolls back; wake latch; first cancel cause wins; pump keeps listener snapshot; claim splices before claims; resume repair barrier.
- New APIs: Agent::steer(message), Agent::cancel_cause(), AgentHandle::cancel_cause() (defaulted), RequestError.retry_policy, llm ModelInfo.retry_policy, Context::owned_plugin.
- Removed: Agent::dispose(&persistence). Use Agents::dispose_agent.
### spine3 fixes, same copy-back as (b)
- Factory unload starts every tracked teardown at once and joins them with the admitted startup work (blocker 1). Agents::dispose_all is concurrent too.
- Idle and restart ordering (blocker 2): a driver publishes `idle` before its activity resolves. A latched restart publishes `idle` then `running`. A wake that arrives while `idle` is being published is deferred to the next driver. A wake on a live, non-aborted activity no longer latches (spine3 item 3).
- Membership (blocker 3): Agents::dispose_agent refuses an agent that another agents service created, with the error `agent "<id>" belongs to another agents service`.
- Item 9: settlement now uses the pinned BlockAssembler semantics. It covers open deltas, drops truncated tool calls on max-tokens, and keeps the provider's replay envelope, filtered in the same positions. An envelope whose block count disagrees is dropped.
- Item 8: each retry prepares its call (model info, tools, config) again. llm-replay now reads `providers[].retryPolicy`, resolved through `llm_retry::Policy::to_json`.
- Item 12: on resume, the interim sandbox and approval policy adopts the last recorded `sandbox/mode` / `approval/policy` mode.
- Item 11: the JS unload is an acknowledged request, so the Rust effect is async and awaits the JS release. Reactivation and unload share one release.
- Test sync: unload_during_created_listener_fails_the_create now uses an entry handshake.
### (b) ask 26: landed
- `SessionPersistence.live: Arc<LiveSqliteSessions>` is the process's one live store. Share it via `persistence.live.clone()`.
- New event `plugin_host::registries::agents::AgentAssistantStream` ("agent/assistant-stream", `Fn(&AgentRef, &Value)`), receiver-filtered. Frames use the original AssistantStreamFrame shape:
  - start `{type, attemptId:"<sessionId>:<n>", revision, turn, step}`;
  - chunk `{type, attemptId, revision, index, time, chunk}`, where `time` is the durable stream's time;
  - end `{type, attemptId, revision, index, outcome:{kind:"committed", eventType, seq} | {kind:"abandoned"}}`, published after the settlement commits.
- Spine agents are NOT entered into LiveAgents, because that would create a second job owner. Session-host's follow should listen to agent/assistant-stream and feed its SessionSignals hub.
- Session-host note: LiveSqliteSessions::with_signals is a builder. With one shared Arc, the hub has to become settable after construction (for example a OnceLock) in session-host's override of live.rs.
### Ask 4 prep (d)
- ToolOutcome derives Default. Write literals with `..ToolOutcome::default()`.
- The ask-4 fields are ready in the check copy and land once the literals are converted:
  - `value: Option<Value>`;
  - `error: Option<ToolFailure{message, info: Option<ToolErrorInfo{name, code, reason?}>}>`;
  - `ToolOutcome::failure(message, info)`;
  - `ToolOutcome::success(content, value)`;
  - tool/result persists only `error: info`, and never `value`;
  - pre-dispatch abort gives `Error: tool call aborted before dispatch` {AbortError, ABORTED_BEFORE_DISPATCH};
  - unknown tool gives `Error: unknown tool "<name>"` {ToolNotFoundError, UNKNOWN_TOOL}.

## Spine landed, 2026-12-12 afternoon (replacement spine worker)
### Ask 4 (d, part): in shared, shared check exit 0
- plugin_host::registries::tools:
  - `ToolOutcome { content, is_error, meta, value: Option<Value>, error: Option<ToolFailure> }` (Default);
  - `ToolFailure { message, info: Option<ToolErrorInfo> }`;
  - `ToolErrorInfo { name, code, reason: Option<String> }`.
- Constructors: `ToolOutcome::failure(msg, info)`, `ToolOutcome::success(content, value)`; `ToolOutcome::error(text)` also sets `error`.
- `TOOL_ABORTED_BEFORE_DISPATCH`.
- tool/result persists `error: info` only, never `value`.
- Pre-dispatch abort and unknown tool use the original's texts and identities.
- Asks 5/20/21 (pre-execute, finalizeContent, post-execute, tools/result) are still open in (d).
### session_history publish double-offload: fixed in shared
- publish() projects image/offload once.
- Test: session_history::publish_tests::published_image_offload_projects_once.
### Ready in the check copy, copy-back after mutation checks and replay
- (c) ask 11:
  - `Agent::run_maintenance(job: FnOnce(Signal)->Fut<Result<T>>)`, and `AgentHandle::run_maintenance(MaintenanceJob) -> BoxFuture<Result<Value>>` (defaulted).
  - A second claim fails with `agent "<id>" already has active work`. A wake meanwhile is latched and replayed once the task settles. `cancel` aborts the task's signal. Status stays idle.
  - `Agent::append_if_seq(expected, kind, data, sources, surface) -> Result<Option<u64>>`, and `AgentHandle::append_if_seq` (defaulted).
  - `BufferedSessionEvents::append_if_len`.
- spine4 blockers:
  1. A publication drop guard clears `publication` and tears down an abandoned agent.
  2. Publication runs inside maintenance (pinned index.ts:621), so a created listener's wake is held, and a failed creation keeps the input queued without running it.
  3. `SessionPersistence::hold()` -> PersistenceHold: the agent loop holds it while installed, and persistence closes writers only after the loop's teardowns. `SessionPersistence::new(store, live)` is now the constructor.
  4. The JS hook frame is written before any abort frame.
- SHOULD-FIXes also fixed:
  - turn/end keeps the first cause, even after disposal;
  - no `start` frame or attempt for an already-aborted step;
  - manual JS effect releases are awaited by unload.
- Not done:
  - commit-to-snapshot gap (spine3 item 5);
  - agentflow interim_host direct mutations (spine3 item 7, agentflow's file).
- Thread policy (2026-12-12): no new cross-thread host APIs until briefs/thread-policy.md is settled.

## Spine landed, 2026-12-12 evening: (d) asks 5/20/21 and 30 (replacement spine worker)
### One tool pipeline in `plugin_host::registries::tools`, runtime thread only
- Order per call: tool/call append → caller-abort check → `tools/pre-execute` → `Ask` routing → dispatch through `tools/execute` around the body → `tools/post-execute` → `ToolHandler::finalize_content` → `tools/result` → tool/result append.
- After the batch: `additional_contexts` are injected into the next step.
- `concludes_turn` on a successful result ends the turn at its step (`ToolBatchResult.concluded`).
- Events:
  - `ToolsPreExecute`: Waterfall<ToolExecution, PreToolDecision{Allow | Deny{reason, info} | Cancel | Ask{reason, display_reason}}>.
  - `ToolsExecute`: Waterfall<ToolExecution, ToolOutcome>.
  - `ToolsPostExecute`: Waterfall<PostExecute{exec, result}, PostToolDecision{Accept{content?, value?, additional_contexts} | Block{feedback, info?, additional_contexts}}>.
  - `ToolsResult`: Fn(&ToolExecution, &ToolOutcome).
  - All four are receiver-filtered by the agent id.
- `ToolExecution {agent: Option<AgentRef>, parent, root_call_id, turn, step, call_id, name, arguments, call_seq, signal}`.
- `ToolOutcome` gains `additional_contexts: Vec<Value>` and `concludes_turn: bool`; both default.
- `ToolHandler::finalize_content(&exec, &outcome) -> Option<Vec<Value>>` is a defaulted trait method, so no `ToolDefinition` change.
- Approval: `Tools::set_approval(Option<Arc<dyn ToolApproval>>)`. Without one, `Ask` denies APPROVAL_UNAVAILABLE with the original text. Rejected, cancelled and unavailable use the original texts and codes.
- Abort results:
  - before the body: "Error: tool call aborted before dispatch" {AbortError, ABORTED_BEFORE_DISPATCH}, which skips post-execute;
  - after a successful body: "Error: tool call aborted" {AbortError, ABORTED}.
- A failing `tools/execute` wrapper skips post-execute, as in the original.
- `Tools::execute` now returns `Result<ToolBatchResult, String>`.
### Ask 30: `plugin_host::Invocation`, a task-local id
- API: `fresh()`, `current()`, `scope(fut)`, `sync_scope(Option, f)`, `spawn(fut)`. `spawn` captures and re-scopes, on the current runtime only.
- `Commands::execute` runs the handler under the caller's invocation, or a fresh one. Callers that need the id wrap the call in `Invocation::scope`.
- `Agent::wake` spawns `drive()` through `Invocation::spawn`.
- Session and inbox observers run under the invocation of whoever read (appended) the rows (`Snapshot.invocation`).
### Known differences
- No tool guards (`checkGuards`).
- No signal fusion for `tools/execute` wrappers (ask 37): a wrapper cannot hand the body its own deadline signal.
- No output-schema validation or `render`: handlers produce content themselves, so a post-execute `value` replaces only the canonical value.
- JS plugins: `tools/*` listeners are not bridged yet.
- Thread-policy ratchet: tools.rs `send_sync` rises 1 → 3 (`ToolsResult` listener, `ToolApproval` trait), following the existing listener pattern until the Rc-listener step.

## Spine landed, 2026-12-12 night: (e) asks 7, 2, 24, 34 and spine6 fixes (replacement spine worker)
### Ask 7: in `plugins::agent_loop::Agents`
- `create_with(owner: &Context, CreateAgentOptions{session_id, meta: AgentMeta{cwd, parent_session, is_seeded, origin, delegation_depth, agent_preset}, inherited_event_count, seed, parent_source, agent_options: AgentOptions{provider, model, reasoning_effort, max_tokens, subagent_depth}, signal, setup})`.
- `resume_with(owner, ResumeAgentOptions{session_id, agent_options, signal, setup})`.
- The types live in `registries::agents`.
- `AgentSetup` = `FnOnce(Context /*agent scope*/, AgentRef) -> BoxFuture<Result<(), String>>`.
- Semantics:
  - The agent's scope fiber is a child of `owner` (receiver = id).
  - `setup` runs inside publication: after the Session exists and before the agent is listed (`agents.get` and `list` don't see it yet) and announced.
  - A setup error or panic rolls back with one `agent/disposed`.
  - When the owner ends, it disposes the agent.
  - A seed is written as the constructor log: the seed, then `session/end-seed {inherited: true}` at a seeded child's inherited cut (a plain marker otherwise). With `parent_source` it is stored as a fork (`SessionPersistence::fork_inherited`); otherwise it is appended after creation.
  - JSONL cannot create an inherited Session without a fork source.
  - A fired signal fails with `agent "<id>" creation aborted`.
- New defaulted AgentHandle methods:
  - `followup`, `steer`, `cancel(CancelCause, keep_inbox)`, `when_idle`, `seq`;
  - `options()`;
  - `model_current()`: the recorded selection (pending, else last used, from the pinned `modelSelection` fold), else the options' route;
  - `model_select()`: appends `model/selection`, a no-op when the selection is unchanged;
  - `flush() -> Result<bool>`.
- The loop's request route now comes from `model_current()`.
- Known difference: `reasoning_effort` and `max_tokens` are stored and reported, but not yet sent with the request.
### Ask 2
- `Context::scope_chain() -> Vec<u64>`: fiber ids, nearest first (`scopeOf` with ancestry).
- `Fiber::ancestry()` is now pub.
### Ask 24
- A tool registered through an agent-scoped context (receiver set) is visible and callable only for that agent, and shadows a global tool of the same name.
- New `Tools::definitions_for(agent)`. `definitions()` is global-only. The loop advertises `definitions_for(self)`.
### Ask 34
- When a fiber unloads, the effects older than a pending asynchronous disposer (listeners, hooks) are removed only after it settles, as cordis awaits each disposer in turn.
### spine6 fixes
1. Policy and the body see parsed arguments (`parseArguments`); tool/call keeps the raw text.
2. Every host spawn that can append carries the caller's `Invocation`: the agent driver, teardowns, async disposers, `spawn_cleanup`. `Invocation::sync_scope(None)` masks an enclosing invocation. Landing together with sdk-server's query-ownership switch.
3. Calls the aborted batch never started record only tool/call plus the synthetic tool/result: no pipeline, finalize or `tools/result`.
4. After an abort, a body that never ran (including a wrapper returning without `next`) gives ABORTED_BEFORE_DISPATCH; a wrapper Err after an abort is an AbortError by `bodyInvoked`.
5. The blocked failure message follows `failureMessageFromContent`.
- Item 8 (Send+Sync bounds) waits for layer C. NITs 9–11 are not done.

## 2026-12-12 evening — new asks queued by the integrator (after (e) and the spine6 fixes)
- **51 live Loader for HMR**: plugin_host::loader is mount-once. hmr.reconcileProfile (plugin-manager index.ts:1359-1402, config-editor index.ts:214) needs app-boot recomposeProfile applied to the live loader: stop/restart/update an entry by id, update the root Include, publish runtime resolution; then a `Recomposer` impl (trait defined by the hmr worker, runtime/src/plugins/hmr/) over it, reusing runtime/src/profile_recomposition.rs (trait Loader). Until then hmr is not provided (truthful restart-required).
- **52 ToolInvocation.root_call_id**: ToolExecution has root_call_id but ToolInvocation (handler side) does not (shell report 2026-12-12).
- From thread-policy (after (e)): step 0 = run the mailbox loop in sdk_cli::run and provide it as hostMailbox; apply integrator/thread-policy/spine.patch (68 debug assertions).
- **53 loader entries**: loader::mount records every row (incl. disabled) as plugins::plugin_inventory::LoaderEntry { id "include:<row id>", options, enabled (effective, with ancestor groups), fiber Option<EntryFiber{uid, phase, error}>, base_url, tree_entry_id }, provided as LoaderEntriesService(Arc<dyn LoaderEntries>) under "loaderEntries" (plugin-manager report 2026-12-12). Related to 51 (live loader).
- **51 addendum (integrator decision 2026-12-12)**: the Recomposer trait to implement is in the hmr report (runtime/src/plugins/hmr/mod.rs: prepare / loaded_modules / recompose, provided as Arc<RecomposerService> under "profileRecomposer"). loaded_modules: return Some(vec![]) for a native-only process (config-only changes then apply without restart, as on the original desktop); with js-host `file:` plugins loaded, return their entry URLs, or None if not inspectable.

## Spine, 2026-12-12 late: thread-policy step 0 and integration asks 46/47/50/52/53/51 (replacement spine worker)
- **Thread-policy step 0.** `sdk_cli::run` runs the host `MailboxLoop` as a `spawn_local` task inside a `LocalSet` around the main runtime, and provides the `Mailbox` as `hostMailbox`. At the end: `mailbox.shutdown()`, then root disposal, then the loop is joined.
- **spine.patch** (68 asserts) is applied. One hunk in `publish` was re-applied by hand.
- **Log-mode lib run:** `DSH_HOST_THREAD=log`, all lib tests. Only the 3 synthetic self-test sites fire. The agent_loop cross-thread test was rewritten for a single runtime thread (observer removed by an earlier observer of the same notice).
- **46.** The interim `workingDirectory` follows moves, as in pinned session/working-directory:
  - `get` = the latest `workspace-root/change`, else the header directory, else the process directory;
  - `set(path)` resolves against the current directory, refuses missing directories, appends `workspace-root/change` and queues the change notice;
  - `ensure` records the root when none is recorded, and falls back to the header directory with the "unavailable" notice;
  - one operation runs per Session at a time.
- **47.** `@deepseek-ai/dsh-session-projection` is in the core catalog and provides `sessionProjections`.
- **52.** `ToolInvocation::root_call_id()` returns the call's own id (the port dispatches no nested calls). It is a method rather than a field, so no literals break.
- **50.**
  - `Commands::register` keeps the registering context's receiver.
  - `Commands::list_for(&AgentRef)` gives the global commands plus that agent's own scoped commands, which shadow globals of the same name; sorted by name.
  - `find_for(name, agent)` follows the same rule, and `execute` resolves through it.
  - `list()` and `find()` are global-only.
- **53.**
  - `loader::mount` records every row in `MountReport.entries: Vec<MountedEntry{id: "include:<row id>", options (the row's own options, without a group's children), enabled (with disabled ancestor groups), fiber: Option<Arc<Fiber>>, base_url, tree_entry_id ("include" at top level, "include:<group id>" inside a group)}>`.
  - `MountedEntry::phase()` gives pending/loading/active/failed/unloading, or None.
- **51.**
  - `plugin_host::loader::LiveLoader::mount(ctx, rows, Arc<dyn Catalog>, base_url) -> (Arc<LiveLoader>, MountReport)`.
  - `entries()`.
  - `recompose(rows, required_ids) -> Recomposed{errors, unsupported, warnings}`: unchanged entries keep their fiber; changed ones restart with their whole subtree; new ones start; removed or newly disabled ones stop; warnings name required entries left inactive.
  - sdk_cli mounts through it and provides it as `liveLoader`.
  - The `LoaderEntries` and `Recomposer` adapters go in when plugin_inventory and hmr are declared (adapter code in the spine report).
- **54 agent context by id**: a host API to get an agent's Context from its id (e.g. Agents::context_of(id)), so plugins can register agent-only tools (ask 24) for agents they did not create — MCP on-demand loaded tools (mcp report 2026-12-12, B11).
- **55 stream-mode Remote**: ServiceBridge::call returns one value; the original's @Remote({mode:'stream'}) methods (mcp manager watch(signal), job/session/terminal/workspace controllers, deepseek-account) need a stream form over the bridge (open → next()* → close, abort by signal). expC built its own TerminalRoutes for the desktop; unify there.
- **56 volatile config**: loader/volatile-update + internal/config (fiber update with new config in place) — part of 51's live loader; mcp McpServerManager::reconfigure(servers) is ready to be called from it.
- **57 Fiber parent accessor**: a public way to walk a fiber's ancestors (action-cards' ancestor-fiber stopping check; plugin-manager report 2026-12-12).
