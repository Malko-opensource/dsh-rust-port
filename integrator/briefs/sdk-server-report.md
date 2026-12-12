SDK server report (packages/sdk/server → runtime/src/sdk_cli/server.rs)

The EOF deadlock is fixed and the original server is ported faithfully as far as the host allows. The replay is unchanged at 5/48: no scenario lost and none gained. The new code is in the shared crate and the lib and tests compile there. No commits.

**What was ported, by file** (all in /Volumes/Backup/dsh-rust-port/runtime/src/sdk_cli/)
- `server.rs`, a rewrite:
  - index.ts `apply`: injects `agents` and `workingDirectory` (was `agents`, `llm`), reads `maxTokensAsSuccess` and `startupWaitMs` as in the original schema, and publishes `sdkSessionActivation`. It still publishes `sdkServer`, because sdk_cli.rs looks the server up by that name.
  - Transport framing from transport.ts: only a frame with a string or number `id` and a string `method` is a request. Notifications and response frames are dropped (the old code ran id-less frames). Non-object `params` become `{}`. One read can carry several frames. Failures are `-32603` with the error message.
  - server.ts: session records holding the live failure and the disposal time. Concurrent creations of one session share a single creation.
  - `assertLiveAgent`, with the original disposal-context texts.
  - `wait`, `initialize`, `prompt`, `query`, `resume` and `handleRequest`, with the original validation order and error texts.
  - Explicit time zones are canonicalized through `schedule_calendar::canonical_zone`; when none is given, the process zone (TZ or /etc/localtime) is sampled.
  - Teardown: one shared shutdown task; it removes the server's listeners before disposing agents; command and creation drain.
  - process-events.ts, reduced to recording "stdin closed" and the unloading state.
- `server/query.rs`: query-content.ts, query-input.ts (builtin identities and Chinese aliases) and query-activity.ts. The activity emits `session.query.completed`; the original's AsyncLocalStorage becomes a tokio task-local.
- `server/tests.rs`: 26 tests.

**Blockers fixed**
1. **EOF deadlock.** End of input now starts the shared shutdown straight away. In-flight requests are joined only afterwards, and the ones still unsettled are dropped, as the original's exit does. A pending `session/wait` gets "session agent was disposed outside the server: main; the runtime is shutting down; last process event before teardown: stdin closed at <ISO>".
   - Racing `shutdown` requests all wait on one teardown and get the same answer.
   - Serving ends only after a successful shutdown answer, and later input is not served.
   - The SDK's own listeners are removed before disposal, so no notification follows teardown.
2. **`session/wait` correctness.** Ownership is rechecked before and after each idle (the same Arc in the registry). Wait requires `status()==Idle` and an unchanged session sequence across a yield.
   - It rejects a live `agent/error` failure that no later durable `turn/end` superseded.
   - The old inbox-pending check is gone. It could spin forever on a returned message, and the original doesn't have it.
3. **Readiness services.** Done as described under `server.rs` above.

**Tests and commands**
- In /Volumes/Backup/dsh-rust-port-checks/core-sdk-server/runtime: `/Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib sdk_cli::server` gives 26 passed, 0 failed.
- Ported cases come from:
  - query-input.spec (the full table)
  - time-zone.spec
  - wait.spec: live failure that is retained then recovered; represented turn error
  - server.spec: unknown method; disposed-outside-server texts; own shutdown reported to a pending wait; coalesced creation; whole-agent status forwarding; initialize validation (maxTokens 0, -1, 1.5, 2^53, reasoningEffort, approvalRequests, missing provider, missing cwd)
  - plugin-apply.spec: racing shutdowns; frames after exit
  - protocol framing
  - the EOF deadlock case itself
- Mutation check, using four env-switched mutations in one build. Each was caught, and the mutations are reverted.

| Mutation | Tests that fail |
|---|---|
| Join requests before shutdown on EOF | 1, the EOF test, which deadlocks to its 10 s guard |
| Ignore the failure in wait | 1 |
| Keep listeners through teardown | 2 |
| `assert_live` always succeeds | 3 |

- Shared crate: `cargo-q.sh check --offline --lib --tests` in /Volumes/Backup/dsh-rust-port/runtime finishes with no errors and no server warnings. The tests were run in the check crate, whose code is identical apart from comments and a `#[cfg(test)]`.

**Replay**
- Baseline spine-sdk was 5/48. After: 5/48 with the same five passing: retained V3 max-tokens, bash-tool, max-tokens-continue, multi-turn, text-turn.
- Command: build through cargo-q, copy to /Volumes/Backup/dsh-rust-port-checks/core-sdk-server/dsh, then from /Volumes/Backup/dsh-rust-port run `node tools/original-replay.mjs run --port …/dsh --name sdk-server snapshots/sdk`. The report is at /Volumes/Backup/dsh-rust-port/inventory/replay/sdk-server.json.
- Four scenarios that were already failing now fail earlier, with the original's own error for a missing service:
  - account-provider-signout: no adapter for `deepseek-account`. The old code accepted any provider whenever an `llm/stream` listener existed.
  - command-attachments and inline-image-prompt: there is no attachment store.
  - session-resume: `permissionMode` needs the permission-presets service.

**Known differences, each with its reason**
- Shutdown disposes every agent, not just the server's records. The registry has only `dispose_all` (ask 17).
- No descendant wait or drain, and no `subagent.started` / `subagent.finished`. There is no `subagents` service, `session/created` event or `subagent/end` event yet.
- No `approval/request` or `user-question/ask` bridging, and no outbound requests. Those events live in modules that aren't registered (permissions; user-questions isn't ported). The flags are stored.
- `working-directory/get` uses `interim::WorkingDirectory::get`, which does no `ensure` recovery, and `/set` returns "not available in the Rust runtime yet". Both swap once the trait lands, as you suggested.
- `initialize` skips `llm.resolveCallConfig`. Reasoning effort and maxTokens are validated but not passed to the agent (ask 19).
  - `deepseek-official` with no adapter is accepted only when an `llm/stream` interceptor exists, standing in for the DeepSeek fallback route this build doesn't have.
  - The startup wait is a no-op because there is no MCP manager. The loader-settlement await is also a no-op, because Rust mounting is synchronous.
- Images in prompts are rejected with the original's no-store error, since no attachment store is composed.
- `permissionMode` on resume is rejected because there is no permission-presets service. Schedule-restored sessions (`schedule/resolve-agent`) aren't ported because there is no schedule event.
- Disposal context leaves out "first plugin unloading" because the host has no `internal/status`. The only process event recorded is "stdin closed"; there are no signal or failure hooks.
- The session cwd is the realpath of the longest existing ancestor. This stands in for `fs.resolve`, since the fs service isn't registered.
- `prompt` requires a non-empty string `sessionId`; the original doesn't validate it. This only affects malformed input.
- Query activity: there is no goal-service listener (`goal/activation-changed`, `goalUnavailable`), so goal outcomes come only from durable `goal/change` events. Events from a driver spawned by the command don't count as "own" because tokio doesn't propagate task-locals into spawned tasks; Node's AsyncLocalStorage does.

**Interim workarounds, marked in the code**
I assumed your numbering is A=15, B=16, C=17, D=18, later=19.
- Ask 15: a disposal-hang note at teardown.
- Ask 16: the wait loop yields and rechecks status, so the idle race can spin until it settles.
- Ask 17: `dispose_all`.
- Ask 18: `next_seq` counts `snapshot_events`.
- Ask 19: agentOptions and `resolveCallConfig`.

**Hooks needed from others**
- Spine, asks 15–19 as sent earlier.
- Later, from the integrator: a `subagents` service (`waitForTreeWork`, `drainDescendants`, `rootOf`); `session/created` and `subagent/end` events; `approval/request` and `user-questions/request` events in the host; an attachments service; a `workingDirectory` trait with `ensure` and `set`.
- The spine can delete `sdk_cli/output.rs` and its `pub mod output;` line, because nothing uses `Output` any more and it now raises a dead-code warning.
- No registration lines are needed: sdk_cli.rs already resolves `server::SdkServerPlugin`.
- Adapter-map entries, original path → port path, scope:

| Original | Port | Scope |
|---|---|---|
| packages/sdk/server/src/index.ts, server.ts, process-events.ts | runtime/src/sdk_cli/server.rs | partial: subagent, approval, user-question, schedule, goal and attachment parts are blocked on services |
| packages/sdk/server/src/query-content.ts, query-input.ts | runtime/src/sdk_cli/server/query.rs | full |
| packages/sdk/server/src/query-activity.ts | runtime/src/sdk_cli/server/query.rs | partial: no goal-service listener |
| packages/sdk/server/src/user-questions.ts | — | not ported (blocked) |

**Blocked or not done**
- These SDK specs stay unported because they need services the host doesn't have:
  - shutdown.spec (descendant drain)
  - wait.spec parked-child cases
  - disposal-context first-plugin-unloading
  - approval.spec, user-questions.spec, the subagent notification cases in server.spec
  - plugin-apply startup-wait and MCP cases
- No replay scenario is expected to flip from my side alone. The command and goal query-completion scenarios (goal-rounds, manual-compact, plan-review, permission-switch) also need their command packages registered.
- One build attempt failed on another worker's in-progress edit in `experimental/environment/js_value.rs` (a u32/u64 mismatch). A later retry built fine.

Files are in /Volumes/Backup/dsh-rust-port-checks/core-sdk-server/:
- farm.sh
- server.rs.baseline (the original shared server.rs)
- test1.log, test2.log
- shared-check.log
- replay1.log
