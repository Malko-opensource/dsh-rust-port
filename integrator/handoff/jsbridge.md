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
