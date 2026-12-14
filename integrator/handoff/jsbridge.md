# jsbridge: plugin_host events for local JavaScript plugins

## 2026-12-13 (new Mac): agent/created, commands.find/register, agent.ctx.plugin, llm/stream

Worker: sdk. Check crate: `~/factory/dsh-rust-port-checks/core-jsbridge`. It is a real-file copy of the shared `runtime/` (target is linked to `~/dsh-build/core-jsbridge`) plus a real copy of `tools/`. `inventory/thread-policy-baseline.json` is copied from shared, and `desktop` links to shared. The binary is `core-jsbridge/dsh-jsbridge`.
Deliverable: `integrator/jsbridge.patch` (3 files). It passes `git apply --check -p1` against shared.

### Files
- `runtime/src/sdk_cli/js_host.rs`: the Rust side.
- `runtime/resources/sdk-cli-js-host.mjs`: the Node child, loaded with `include_str!`.
- `runtime/src/sdk_cli/js_host_tests.rs` (new): 11 tests against a real Node child.
- plugin_host/ and the shared mapping files are untouched.

### What is bridged now
- **`agent/created`**: a hook frame with no signal. The payload is `{agent}`. The original also passes `source` and an optional `signal`; both are absent here and listed below.
- **`agent.ctx.plugin(def)`** (the only bridged member of `agent.ctx`; any other member throws "agent.ctx.X is not bridged ... yet"):
  - Rust mounts `def` as a new `JsPlugin` in the agent's scope with `agent.context().plugin(..)`, so its receiver is the agent id.
  - Its apply runs in Node while the runtime thread waits in `request_blocking`, the same way plugins load. This does not deadlock: the stdout reader OS thread settles that waiter.
  - The JS promise rejects if the fiber fails.
- **`commands.find(agent, name)`**:
  - It is synchronous, as in the original. It answers from the agent's command view, which Rust attaches to every hook frame and refreshes on every call reply inside that invocation.
  - It only works for the agent of the running hook; otherwise it throws.
  - The handler it returns carries a token for the native `Arc` handler, kept as a `Weak` in `JsHost.natives`. Calling that handler directly throws "not bridged".
  - Repeated finds return the same object.
- **`commands.register(def)`**:
  - Supported only while the plugin applies; at any other time it throws. Registrations travel back with the apply result.
  - Rust registers them in the native `Commands` registry under the plugin's fiber.
  - `{...found, name}` reuses the native handler. A JS handler runs in Node through a `command` frame, and its result is normalized like the original's `normalizeResult`.
  - The disposer: before unload it sends `unregister`. If called while the plugin is still applying, it simply drops the unsent entry.
- **`llm/stream`** (waterfall):
  - Each call creates a `JsStream`. Every Rust pull sends a `pull` frame.
  - The Node handlers chain in registration order around the downstream. Their `next()` pulls the downstream through `$stream.next`, which is routed through a per-stream channel to the waiting `JsStream`. So the downstream runs in the consumer's own task and async context.
  - If a listener throws, the stream ends with one terminal `failure_chunk("llm/stream listener failed: ..", "UNKNOWN")`.
  - Dropping the stream early sends `close` (Node calls `generator.return()`) and removes the outstanding waiter.
- **`agent/turn-stopping`**: unchanged.
- **Every other event still refuses the plugin**, with "listener for "X" is not bridged to JavaScript plugins yet".

### Survey: listeners registered by JS plugins in the SDK snapshots
| event | fixtures | status |
|---|---|---|
| agent/created | command-identity/runtime.mjs, serial-created.mjs, parent-sandbox-override.ts, scoped-tool-subagent.ts, team session-mode-fixture.ts | bridged |
| llm/stream | manual-compact/capture-requests.mjs (used by command-identity, manual-compact, permission-switch, goal-rounds, plan-review, command-attachments, team-default-enabled), account-signout.mjs, checkpoint-observer.mjs | bridged |
| agent/turn-stopping | text-turn, background-wait-steer | already bridged |
| agent/pre-step | approval.mjs, serial-created.mjs, subagent-activation-limit.ts, subagent-send-message-fence.ts | NOT bridged: a waterfall with a `next` and a decision object |
| tools/pre-execute, tools/result | background-wait-steer, ptc-cancel, tool-error-details | NOT bridged: the exec object carries methods (`exec.agent.cancel`, `exec.agent.ctx` used by PtcToolRegistry) |
| tools/execute | subagent-settlement-barrier.ts, session-mode-fixture.ts | NOT bridged: same exec surface |
| session/event, agent/status, agent/inbox/inserted | subagent-activation-limit.ts, subagent-send-message-fence.ts | NOT bridged: synchronous listeners; an async bridge would change ordering |
| session/flush | minimal-image-compaction/checkpoint-observer.mjs | NOT bridged: the fixture also needs synchronous `ctx.sessions.get` and `sessionPersistence.open` |
| internal/dispatch | serial-created.mjs | NOT bridged |

Several of those fixtures are `.ts` files, and their other services (agentTeams, subagents, loader.import, llm.registerAdapter) are not checked here.

### Verification
- Area tests: `cargo-q.sh test --offline --lib sdk_cli::js_host` gives **11 passed**. Logs: `core-jsbridge/test3.log`.
- Mutation checks, each restored with cmp:
  - dropping the reply-side `commands` refresh fails the command-identity test;
  - downstream replies forced to null fail both llm tests;
  - the disposal-during-apply splice removed fails its test;
  - the Drop waiter removal removed fails its test;
  - the stable find cache removed fails its test.
- `cargo-q.sh check --offline --lib --tests`: rc 0, with no warnings in js_host.
- Thread policy: no file rises. js_host.rs is still at thread 1 (the existing reader). The farm total is 213 against a baseline of 216; the drops are pre-existing.
- SDK replay (`node tools/original-replay.mjs run --port core-jsbridge/dsh-jsbridge --name jsbridge snapshots/sdk`, repeated with the final binary as `jsbridge-final`, same result): 5/48. The baseline five still pass (retained V3 max-tokens, bash-tool, max-tokens-continue, multi-turn, text-turn). Changed against cycle5-desktop2:
  - **command-identity**: was STACK_TRACE_ERROR / a 120 s wait. It now runs both turns and all three `/access` commands (success, success, error), and fails only at the `sessions` comparison. The reasons are not the bridge: the system prompt lacks the `context:file-reference` and `tool:schedule` sections, and the time-context clock is not frozen (2026-10-16 expected).
  - **manual-compact, permission-switch, goal-rounds**: were ENOENT (no requests file, because the capture plugin was refused). They now fail at `sessions` for the same two reasons. manual-compact additionally lacks skill entries (office, official-plugins, personalized-pages).
  - **team-default-enabled**: was ENOENT. It now fails at `orderLogs` because the port wrote no child session (team mode).
- GPT review:
  - Round 1 (`reviews/jsbridge.out`) raised one BLOCKER, a claimed deadlock in agent.ctx.plugin. I disputed it with evidence, and round 2 found no hanging interleaving.
  - Its two SHOULD-FIX items are fixed: disposal during apply, and the waiter leak when a stream is dropped mid-pull.
  - Round 2 (`reviews/jsbridge2.out`) raised one SHOULD-FIX: find's handler identity and behaviour. Fixed: finds are now stable and a direct call fails loudly.
  - No BLOCKER remains.

### Known differences and limits
- The `agent/created` payload has no `source` or `signal`. The port's AgentCreated listener receives only the AgentRef; a host API would be needed for both.
- The handler from `commands.find` cannot be called directly from JS; it throws "not bridged".
- `commands.register` works only during apply. `commands.list(agent)` still goes to the shared CommandsBridge, which returns the global list, not the agent view (plugins/core.rs, the integrator's file).
- The command view carries `input` only as `{attachments: true}`. The port's CommandDefinition has no input hint.
- An inner `agent.ctx.plugin` apply runs while the runtime thread waits. If that apply awaits a promise that needs the runtime (for example an earlier pending service call), it would hang. Removing this needs an async/awaitable apply in plugin_host. This is a host API to list, not done here.
- llm/stream:
  - `options` is the port's `GenerateOptions.body` plus provider and model. agent_loop does not put `purpose`, `maxTokens` or `reasoningEffort` in the body (an agent_loop gap).
  - A listener error becomes failure code `UNKNOWN`.
  - `next()` may open the downstream only once per call.
- `natives` and the JS `nativeDefinitions` cache grow with the number of distinct definitions seen. Dead `natives` entries are pruned on each view.

## 2026-12-14 (new Mac) — tools.register + tools/result for JS plugins (jsbridge2.patch); desktop-context family (sdk-context.patch)

Worker: sdk. Check crate `~/factory/dsh-rust-port-checks/core-jsbridge`, runtime re-copied fresh from shared on 2026-12-14 (after toolchain-1.100 and desktop-core landed; `desktop-core` linked); target `~/dsh-build/core-jsbridge`; binary `~/dsh-build/core-jsbridge/dsh-final`. Two patches, applied in order: `integrator/jsbridge2.patch` (4 files), then `integrator/sdk-context.patch` (6 files). Both pass `git apply --check -p1` on shared in that order; applying both reproduces the check copy byte for byte.

### jsbridge2.patch
- `ctx.tools.register(def)` while a JS plugin applies. Registrations return with the apply result; Rust registers a `JsTool` (`ToolHandler`: `execute`/`execute_in` send a `tool` frame through the existing `invoke`; `output_schema()` = `def.output.schema`). In Node: `def.execute(args, exec)`, then the original pipeline's createSuccessResult steps (lossless snapshot, output-schema validation with the original's `validateJsonSchemaValue`, `output.render`) and `toolErrorResult`/`errorInfo` mapping (HarnessError identity by prototype-chain name; an unclassified cancellation after the caller's abort → AbortError/ABORTED). Refused loudly: finalizeContent, projectContent, presentCall, presentResult, isConcurrencySafe, timeoutMs, guidance, output.presentationMeta, a render result that is not an array.
- `@deepseek-ai/dsh-tools` for local plugins: the pinned original has no built lib/, so literal-sdk.ts could not import `defineTool`. A `module.registerHooks` resolve hook maps exactly that specifier, only on ERR_MODULE_NOT_FOUND, to `runtime/resources/sdk-cli-dsh-tools.js` = the original's packages/core/tools/src/schema.ts bundled with the original's tsdown (60 kB; `@deepseek-ai/dsh-llm` resolved to `@deepseek-ai/dsh-error`, which defines the HarnessError dsh-llm re-exports; the full llm barrel needs the Typert decorator build) plus host-only exports `__dshValidateJsonSchemaValue`, `__dshToolOutputError`. Rebuild: `cd original-841f76d && DSH_ORIGINAL=$PWD DSH_TOOLS_ENTRY=<checks>/core-jsbridge/bundle/dsh-tools-entry.ts DSH_TOOLS_OUT=<checks>/core-jsbridge/runtime/resources ./node_modules/.bin/tsdown --config-loader native --config ../core-jsbridge/bundle/tsdown.tools.config.ts`. Rust writes it once to `$TMPDIR/dsh-sdk-cli-js-host-<sha256 prefix>/dsh-tools.js` (DSH_JS_HOST_DSH_TOOLS).
- `tools/result` (the original emits synchronously and does not await listeners): the Rust listener sends an `emit` frame and waits (request_blocking; the reader thread settles it). Node runs the plugin's listeners synchronously in an invocation with an `effects` list; `exec.agent.cancel(cause, {keepInbox})` there is recorded and Rust applies it right after, before the pipeline returns the result. Listener throws → `ctx.warn`; returned promises are not awaited (rejections → stderr). exec: callId, rootCallId, name, frozen arguments, agent, signal, `token`/`parent` Symbols per call id (per plugin, until that call's own result or the plugin's release). deferContext/toolStep/definition/schema throw. `agent.cancel` anywhere else throws (it could not be synchronous).
- Tests (`sdk_cli::js_host`): literal-sdk.ts verbatim (schema projection, output schema, run, ToolArgsError identity, unload), value validation/render failure/non-array render/plain throw, refused member, cancel.mjs verbatim with a recording AgentHandle (direct call: no cancel; nested: user cancel), tools/result listener effects and failures, cancel outside tools/result.

### sdk-context.patch
- (a) Clock. snapshots/sdk/*/clock.mjs assigns `Date.now = () => 1792108800000` from an effect; the original's time-context (index.ts:191), stream chunk times and session event times all read Date.now(). The port's time-context reads `plugins::now_ms()`. Now: before every frame to Rust the Node host compares Date.now with the native function and sends a `clock` frame when that changes; Rust keeps a per-host entry (`DATE_NOW`, each host changes only its own) and `js_host::date_now()` asks that host for Date.now() (a `now` frame Node answers synchronously). A replacement that throws or returns a non-number: stderr report, system clock (now_ms is infallible). `sqlite_sessions/write.rs job_record_time()` (event and job-record `time`) now reads `plugins::now_ms()`: without it time-context re-injected at turn 2 (pinned clock vs real event times).
  Integrator line (plugins/mod.rs, not in the patch): in `now_ms()` first `if let Some(now) = crate::sdk_cli::js_host::date_now() { return now as i64; }`.
- (b) context:file-reference. The spine's later `Agents::list()` and `SystemPrompt::section_with` (retirement) answer ask 40: file_reference.rs installs the section as the original's installPrompt does, through an agent-scoped child fiber that injects `systemPrompt` (waits for it), on every agent in `agents.list()` at activation and on agent/created, with the original retirement notice; apply fails loudly if `agents` is not the listable service.
  Integrator line (plugins/mod.rs, not in the patch): add `| "@deepseek-ai/dsh-file-reference-local"` to the `matches!` before `context::plugin(name)` and drop it from the "Held" comment.
- (c) tool:schedule: NOT ported. dsh-tool-schedule registers its four tools and the `tool:schedule` section (order TOOL_SCHEDULE 2500, MANAGEMENT_AUTHORIZATION text) only inside `ctx.inject(['schedule'], ...)`, and the port has no `schedule` service on plugin_host: the Schedule store/driver (schedule_activity.rs ScheduleActivity + ScheduleDriver + ScheduleTargets, ~2000 lines) is wired only by the desktop shell (desktop_root SHELL_SERVED `@deepseek-ai/dsh-schedule`, desktop-core backend.rs). Missing: (1) a `@deepseek-ai/dsh-schedule` plugin providing `schedule` (create/list/view/edit/deliveryLimits over ScheduleActivity, its storage under the profile, delivery into sessions through agents, config incl. newSessionIntervalSeconds); (2) the tool package itself: four defineTool tools with the original's output schemas, presentCall cards, isConcurrencySafe on list/view, runForCaller (delegationDepthOf, ScheduleInputError code filtering, internal_error), targetFor (agentPresets.composedPreset), modelTask/formatScheduleLocalTime, and the shared guidance section. Not small.
- Tests: `plugins::context::tests::file_reference_prompt` (existing agents + later agents + unload + retirement notice; deferred until systemPrompt), js_host clock tests (pin, event times, unload restores; failing replacement; per-host entries).

### Verification
- Tests: `cargo-q.sh test --offline --lib -- sdk_cli::js_host plugins::context::tests sqlite_sessions` → 55 passed (26 ignored); item 1 alone (sdk-context reverted in the check copy) `sdk_cli::js_host` → 17 passed. `plugins::context` also has `instructions::tests::baseline_discovery_matches_the_recorded_original` failing in this check copy before and after (byte offset into a path; `target` is a symlink into ~/dsh-build) — untouched file.
- `cargo-q.sh check --offline --lib --tests`: rc 0, no warnings in the changed files. Thread policy: no rise (210 vs baseline 216).
- Mutations (`core-jsbridge/mutations/mutate.py`, each restored and cmp-checked): 14/14 caught (cancel effect, output schema, output validation, error identity, parent token, existing agents, retirement, deferred inject, clock frame, effect order, render shape, cancel scope, clock ownership, event time).
- GPT reviews: `jsbridge2-patch` r1 (BLOCKER deadlock disputed with the protocol trace; 4 SF fixed or answered) → r2 no BLOCKER/SF. `sdk-context` r1 (BLOCKER clock fallback recorded as a known difference with loud stderr; SF accessor, host ownership, agents fixed) → r2 deadlock claim disputed → r3 none → r4 (write.rs) lock-scope claim disputed and made explicit, stall risk = original → r5 none.

### Replay (snapshots/sdk, from core-jsbridge, reports in core-jsbridge/inventory/replay)
- Item 1 binary (`jsbridge2-a`): 5/48, same five as cycle11. ptc-cancel and ptc-cancel-scoped move from STACK_TRACE_ERROR (plugin refused) to running: ptc-cancel now fails at the system-prompt SDK typing (ported tools have no `output_schema()`; `template_echo: string` now matches), ptc-cancel-scoped reaches the cancellation and fails on the tool/result text (`Error: tool call aborted` vs `... aborted: execution canceled; retained variables were preserved`, the PTC persistent runtime's message). ptc-turn: `template_echo` is in the SDK typing now; still fails on the other tools' `unknown` output types.
- Both patches (`sdkctx-final2`): 5/48, same five. Sessions diffs (vitest run directly): command-identity, permission-switch, desktop-context, desktop-ptc-context(-scoped): the only difference left is the missing `tool:schedule` section (file-reference and clock gone). goal-rounds: tool:schedule + the goal completion flow (port writes a `<goal_complete>` notice where the original has the tool result). manual-compact: tool:schedule + the post-compact skill catalog update (office, official-plugins, personalized-pages).

### Known differences
- A Date.now replacement that throws or returns a non-number: the original's callers fail; the port reports it on stderr at each read and uses the system clock. A replacement made inside a timer is seen at the next frame Node writes.
- `agent.cancel` is bridged only inside a synchronous tools/result listener; JS tool definitions with the refused members above fail to register; the `@deepseek-ai/dsh-tools` fallback exports only src/schema.ts (+ two `__dsh` host exports).
