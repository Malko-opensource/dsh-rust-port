PLAN: core-subagent, phase 1 (step 1: reading and planning only; no product code written)

I have not written any code or created the check crate yet. I'm waiting for your approval. I read both briefs, the original packages/subagent/{subagent, fork-in-process, spawn-in-process, tool-subagent, tool-subagent-control, subagent-dsh-sdk}, plugin_host/*, registries/*, plugins/agent_loop.rs, the agentflow interim_host.rs precedent, and the permissions API brief.

Main finding: the subagent manager cannot run on the current spine. It needs agent lifecycle controls that don't exist yet (cancel, steer, maintenance, agent-scoped child fibers, child creation with meta/seed/setup) and a session-query service. The pure pieces can go first. The manager needs the APIs listed in section 2.

## 1. Package → Rust files (all under runtime/src/plugins/subagent/)

**`@deepseek-ai/dsh-subagent`**
- mod.rs: plugin() dispatch for every package name below.
- error.rs: reuses error_classes::port_error_876482762cf7 (SubagentError codes) and contracts::port_error_*.
- types.rs: types.ts and control-types.ts. Reuses contracts::port_control_types_7e6d230e4f1a.
- names.rs, depth.rs, descriptor.rs.
- catalog.rs and projection.rs: the subagentCatalog, subagent (identity) and subagentTiming ProjectionDefinitions on registries::projections. projection-types.ts goes into projection.rs.
- assistant_output.rs, continuation_messages.rs, model_selection.rs.
- structured.rs: the structured_output tool, guard and capture.
- lifecycle.rs: the subagent/start, subagent/end and provider-added/removed Event types. Scoped dispatch uses listeners_for(root id). It also holds epochStopReason.
- consumed_work.rs: a port of core/agent consumed-work.ts foldConsumedWorkForEvent, unless the spine wants to own it.
- activation.rs: ActivationPool, ChildLock and the result fold.
- child_agent.rs, archive_admission.rs, list_children.rs.
- control.rs: request validation and the RemoteError mapping.
- out_of_process.rs, manager.rs (SubagentManager).
- service.rs: the SubagentRuntime ("subagents" service). It holds the Config (maxDepth, maxActiveSubagents), the provider registry, startActivation/rootOf/capacityOf/namesOf/resolveName/sendMessage/interrupt/selectModel/drainDescendants/waitForTreeWork/listDescendants, the remote prompt/interruptByUser/selectModelByUser, and a ServiceBridge.

**Providers**
- fork_in_process.rs: `@deepseek-ai/dsh-subagent-fork-in-process`.
- spawn_in_process.rs: `@deepseek-ai/dsh-subagent-spawn-in-process`.

**`@deepseek-ai/dsh-tool-subagent`**
- tool_subagent/{mod, model_selection, model_selection_settings (the `subagent-model-selection-settings` plugin), preset_selection, list_models}.rs

**`@deepseek-ai/dsh-tool-subagent-control`**
- tool_subagent_control/{mod (send_message, interrupt), list_agents, wait_agent}.rs

**`@deepseek-ai/dsh-subagent-dsh-sdk`**
- dsh_sdk/{mod, run}.rs: spawns `current_exe() --profile sdk` over stdio JSON-RPC with tokio::process.

**Tests**
- tests/*.rs, with Node-recorded expected values in core-subagent/expected/*.json.

## 2. Host APIs that don't exist yet (exact signatures)

### A. Agents / AgentHandle (spine)

1. `Agents::list(&self) -> Vec<Arc<Agent>>`. Your brief says it exists, but it is not in agent_loop.rs yet.

2. `Agents::create_with(&self, owner: &Context, o: CreateAgentOptions) -> BoxFuture<'static, Result<OwnedAgent, String>>`
   ```rust
   pub struct CreateAgentOptions { pub session_id: String, pub meta: AgentMeta, pub inherited_event_count: u64, pub seed: Option<Vec<Value>>, pub parent_source: Option<(String /*session*/, u64 /*end_seq*/)>, pub agent_options: AgentOptions, pub signal: Signal, pub setup: Option<AgentSetup> }
   pub struct AgentMeta { pub cwd: Option<String>, pub parent_session: Option<String>, pub is_seeded: bool, pub origin: Option<String>, pub delegation_depth: u64, pub agent_preset: Option<String> }
   pub struct AgentOptions { pub provider: Option<String>, pub model: Option<String>, pub reasoning_effort: Option<String>, pub max_tokens: Option<u64>, pub subagent_depth: Option<u64> }
   pub type AgentSetup = Box<dyn FnOnce(Context /*agent-scoped*/, AgentRef) -> BoxFuture<'static, Result<(), String>> + Send>;
   ```

3. `Agents::resume_with(&self, owner: &Context, o: ResumeAgentOptions) -> BoxFuture<'static, Result<OwnedAgent, String>>`
   ```rust
   pub struct ResumeAgentOptions { pub resume_session_id: String, pub agent_options: AgentOptions, pub signal: Signal, pub setup: Option<AgentSetup> }
   pub struct OwnedAgent { pub agent: AgentRef, .. }
   impl OwnedAgent { pub fn dispose(&self) -> BoxFuture<'static, Result<(), String>> }
   ```
   Required semantics, as in the original:
   - The agent's context is a child fiber of `owner` with `receiver = id`, so tools, systemPrompt entries and ctx.on registered in setup are agent-scoped and are withdrawn on dispose.
   - setup runs after the Session is announced and before registration and `agent/created`.
   - A failure rolls back and fires `agent/disposed`.
   - header() carries parentSession, origin, delegationDepth, agentPreset and isSeeded.

4. AgentHandle additions:
   ```rust
   fn followup(&self, m: Value) -> Result<(), String>;
   fn steer(&self, m: Value) -> Result<(), String>;
   fn cancel(&self, cause_kind: &str /*"user"|"parent"*/, keep_inbox: bool) -> Result<(), String>;
   fn when_idle(&self) -> BoxFuture<'static, ()>;
   fn inbox_pending(&self) -> (usize /*next_step*/, usize /*next_turn*/);
   fn run_maintenance(&self, task: Box<dyn FnOnce() -> BoxFuture<'static, Result<(), String>> + Send>) -> Result<BoxFuture<'static, Result<(), String>>, String> /*Err if not idle*/;
   fn options(&self) -> AgentOptions;
   fn model_current(&self) -> Option<ModelSelection>;
   fn model_select(&self, s: &ModelSelection) -> Result<(), String>;
   fn seq(&self) -> u64;
   fn inherited_event_count(&self) -> u64;
   fn flush(&self) -> BoxFuture<'static, Result<bool, String>>; // sessions.flush
   ```
   Two more requirements:
   - The `parent` cancellation cause must survive into turn/end. Today Cancellation has only User and Disposed.
   - `agent/error`, `agent/inbox/*` and `session/event` must dispatch with the agent as receiver, so agent-scoped listeners hear only their own agent.

### B. Tools registry (spine)

- Agent-scoped visibility of registrations made under a receiver: `Tools::definitions_for(&self, agent_id: &str) -> Vec<ToolDefinition>`, and the same scoping in dispatch.
- `Tools::restrict(&self, ctx: &Context, r: ToolRestriction) -> Result<Effect, String>`
- `Tools::guard(&self, ctx: &Context, g: Arc<dyn Fn(&ToolInvocation) -> Option<String> + Send + Sync>) -> Result<Effect, String>`
- An emit event `tools/result`: `Fn(&ToolInvocation, &ToolOutcome)`.
- New ToolInvocation fields:
  - `token: u64`
  - `parent: Option<u64>`
  - `root_call_id: String`
  - `conclude_turn: Arc<dyn Fn() + Send + Sync>` (this is `exec.concludeTurn()`)

### C. SystemPrompt (spine)

- `SystemPrompt::section_order(&self, name: &str) -> f64` and `context_order(&self, name: &str) -> f64` (getSectionOrder/getContextOrder for STRUCTURED_OUTPUT, DEPLOYMENT_PERSONA_PREFIX and SUBAGENT_DELEGATION).
- Agent-scoped (receiver) sections and contexts.

### D. Llm (spine)

- `Llm::resolve_call_config(&self, s: &ModelSelection, signal: Signal) -> BoxFuture<'static, Result<(), LlmFailure{code, message}>>`
- `ModelInfo.input_modalities: Option<Vec<String>>`
- `Llm::is_model_in_catalog(&self, provider: &str, model: &str) -> BoxFuture<'static, Result<bool, String>>`

### E. Session services (owner: core-session or spine; please assign)

- A `sessionQuery` service:
  `observe_session(&self, id: &str, signal: Signal) -> BoxFuture<'static, Result<SessionObservation, String>>`
  ```rust
  pub struct SessionObservation { pub header: Value, pub events: Vec<Arc<Value>>, pub inherited_event_count: u64, pub projections: Option<BTreeMap<String, Value>> }
  ```
  It must be live-preferred, and its projections must include subagent, subagentCatalog, inbox, modelSelection and agentPreset.
- `SessionPersistence::stat(&self, id: &str) -> Result<Option<Value>, String>`
- `SessionPersistence::read_events(&self, id: &str, from: u64, count: u64) -> Result<(Value /*header*/, Vec<Value>), String>`
- The inbox, modelSelection and agentPreset ProjectionDefinitions, from their owners.

### F. Optional services

I read these with ctx.get and behave as the original does when they are absent. Tell me if any of them are already ported somewhere:
- `attachments.admit_prompt_content(parts) -> Vec<ContentBlock>`
- `agentPresets` (composed_preset, mount, compose_from)
- `workspaceRegistry.archived_session_ids()` plus the events `workspace/session-activity` (waterfall) and `workspace/session-stop` (emit)
- `agentTeams`
- `scrubbedParentEnv` (dsh-subprocess)

The permissions services already fit (override_of, permissionPresets.current, approval).

### G. Remote faces

I'll expose these as Rust methods and through ServiceBridge::call, for the session-host worker to route:
- `prompt(request: Value, principal: Option<Value>, signal: Signal) -> Result<Value, RemoteError>`
- `interrupt_by_user(child_id: &str) -> Result<Value, RemoteError>`
- `select_model_by_user(request: Value, signal: Signal) -> Result<Value, RemoteError>`

Question: which Rust type is the canonical RemoteError?

### Proposal for missing APIs

As in agentflow, I'd route each missing API through one seam file (plugins/subagent/interim_host.rs), so that the spine's real APIs replace the seam bodies without changes to package code. Seams that can't be faithful (cancel, scoped child fiber) would return errors and be listed as known differences until A–E land.

## 3. Specs to replay

**Tier 1: pure data, no host needs.** Node-recorded expected values:
- subagent: assistant-output, catalog, continuation-messages(-adapter), control, out-of-process, timing-projection, model-selection, child-agent (depth, options, meta parts)
- tool-subagent: model-selection, model-selection-settings, preset-selection, list-models, depth-context

**Tier 2: after A–E.** Through a Rust harness (Root + agent/agent-loop/jsonl persistence + scripted LLM + workingDirectory fixture):
- subagent: service, continuation (180 cases), continuation-inheritance/presets, structured, sibling-messages, list-children, external-activation/lifecycle, activation-policy/presets, archive-admission, parked-wait, run-settlement, local-result, parent-result, factory-settlement, model-selection-lifecycle, working-directory, schedule-tools
- providers: fork-in-process (3 specs), spawn-in-process
- tools: tool-subagent, scripted-provider, tool-subagent-control, list-agents, wait-agent
- subagent-dsh-sdk

That is about 700 cases in total. I will mutation-check the key tests: capacity, depth, name reservation, settlement stop reasons, and structured capture.

## SDK specs and recordings expected to move

**Recordings** (snapshots/sdk, via tools/original-replay.mjs):
- subagent-activation-limit, subagent-continuable, subagent-continuable-inheritance
- subagent-dsh-sdk-diagnostic, subagent-dsh-sdk-dynamic-route, subagent-dsh-sdk-empty-route
- subagent-fork-in-process, subagent-list-agents, subagent-mixed, subagent-send-message, subagent-spawn-in-process
- partially background-wait-steer (list_agents/wait_agent schemas)

Many of these recordings also include other packages' tools (office, goal, todo, skill, web_fetch), so they pass only when those packages land too.

**packages/sdk/server/tests:** server.spec, wait.spec and shutdown.spec (waitForTreeWork/drainDescendants), approval.spec, disposal-context.spec, plugin-apply.spec, and the subagent cases in resume.spec.

## Adapter map

There are no subagent entries yet. I'll report them per file when done.

## Proposed order

1. Tier-1 modules and tests in core-subagent/ now; they need no new host APIs.
2. The manager and service, once A, B and E (sessionQuery) have owners and signatures are confirmed.
3. Providers and the two tool packages.
4. dsh-sdk.

Approve, or adjust the API list and owners, before I write product code.