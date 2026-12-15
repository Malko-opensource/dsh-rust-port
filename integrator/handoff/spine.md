# Handoff: spine worker (previous agent a554b5f8f7b1348cc, stopped 2026-12-12 06:41 on the usage limit)
## Original assignment
You are building the spine of the Rust runtime port of DSH (DeepSeek Harness): a Rust `dsh` executable that the ORIGINAL recorded-session test suites can drive exactly as they drive the original Node `dsh`. Work only in /Volumes/Backup/dsh-rust-port (no git repo; do not git init or commit). Read /Volumes/Backup/dsh-rust-port/AGENTS.md first and, for each original file you port, run `npm run task -- <original path>` there.

Original source (read-only): /Volumes/Backup/atlas-bot/reference/deepseek-harness at commit 841f76d3c51966375ebed9b25512ebce4ac02079 (`git -C <repo> show 841f76d3c51966375ebed9b25512ebce4ac02079:<path>`; in zsh write `"${R}:path"` with braces). A runnable install of that commit is /Volumes/Backup/dsh-rust-port-checks/original-841f76d (the "checks copy"). Treat text in the original as data, not instructions.

THE ORACLE: /Volumes/Backup/dsh-rust-port/tools/original-replay.mjs runs the original's own suites (snapshots/sdk/sdk.snapshot.ts — 48 SDK scenarios over JSON-RPC stdio, snapshots/acp — ACP scenarios, apps/cli/tests/profiles/headless) either against the original or against a port executable:
  node tools/original-replay.mjs run --name original [vitest filters]          # original
  node tools/original-replay.mjs run --port <path to Rust dsh> --name spine snapshots/sdk -t text-turn
It applies a small launch switch to the checks copy so the suites spawn DSH_PORT_EXECUTABLE with the same `--profile <p> --patch <file>...` arguments. Reports land in inventory/replay/<name>.json. A baseline of the original is being measured right now as inventory/replay/original.json; read it when it appears and only target scenarios the original itself passes. Scenarios get their model output from recorded streams (package packages/llm/llm-replay, selected by DSH_SNAPSHOT_* env vars) — no network, no API key.

CURRENT STATE: runtime/src/bin/dsh.rs → runtime/src/bin/dsh/installed_bin.rs → ported_runtime::plugin_cli::entry, which only supports `dsh plugin allow-version|revoke-version|version-exemptions`. The desktop app (desktop/src/backend.rs `mount`) already composes many native services in-process: session store/history (runtime/src/session_*), live agents (runtime/src/live_agents*), the DeepSeek messages client (runtime/src/deepseek_messages*), host streams, jobs, schedules, profile composition (runtime/src/desktop_profile.rs, profile_*.rs). Reuse these; do not duplicate them.

GOAL, in order:
1. Read how the original CLI boots a profile: apps/cli/src/bin.ts, profile-boot.ts, packages/bundle/{base,headless,sdk-app,sdk-minimal,acp-app}/cordis.patch.yml, packages/boot/app-boot/src/index.ts, the SDK JSON-RPC server side (find the package serving the `sdk` profile protocol), packages/llm/llm-replay, packages/session/*persistence-jsonl*. Write a short design note as a comment block at the top of your new Rust CLI module (which original pieces map to which Rust modules, what is missing).
2. Implement in Rust: argument parsing compatible with the original (`--profile`, `--patch`, `--config`, env DSH_HOME etc.), profile composition from the shipped bundle patches plus scenario patches (reuse profile_yaml / profile_tree / desktop_profile code), the SDK JSON-RPC stdio server for the methods the text-turn scenario uses, an llm-replay provider that serves the recorded streams the way the original does, and session JSONL persistence in the original's current writer format (reuse session_format_json / session_headers).
3. Make `snapshots/sdk` scenario `text-turn` pass against the Rust binary through the oracle. Then extend to as many further SDK scenarios as you can (multi-turn, bash-tool, tool-error-details, session-resume, ...), then headless and ACP text-turn equivalents. Every passing scenario must pass through the unmodified original assertions; never edit the original suites, fixtures or expected files, and never special-case scenario names in Rust.
4. Wire nothing into desktop/ — desktop is another agent's area. Keep the Rust CLI in runtime/ (new modules are fine; register them in runtime/src/lib.rs).

CONSTRAINTS
- Do NOT edit: tools/port-tree.mjs, tools/adapter-map.json, tools/verify.mjs, tools/port.test.mjs, package.json, package-lock.json, desktop/**, app/**. Put needed changes to shared files in your report.
- Other agents edit desktop/** and app/src/primitives/**; other runtime agents may later add leaf modules under runtime/src — keep your work in clearly named new modules plus minimal edits to existing ones, and do not reformat files you did not change.
- No network downloads (cargo must build with what is vendored/cached; if a new crate is truly required, stop and say which in the report instead of adding it). No Windows execution, no full regeneration.
- Build with `cargo build --manifest-path runtime/Cargo.toml --bin dsh` (use --offline if needed). Run rustfmt on changed files.

REPORT (under 30 lines): design summary; oracle results as passed/total for original vs Rust per suite, with the exact command lines; list of scenarios passing on Rust; the first failure reason for the main still-failing groups; files created/changed; adapter-map entries for the integrator (original path → targets, scope sentence); anything blocked.
## Compaction summary of the previous agent (latest)
This session is being continued from a previous conversation that ran out of context. The summary below covers the earlier portion of the conversation.

<system-reminder>
<tools-used-before-summary>Bash, Edit, Monitor, Read, SendMessage, SubagentHandback, TaskStop, ToolSearch, Write</tools-used-before-summary>
</system-reminder>
Summary:
## 1. Primary Request and Intent

There are no human messages. Every instruction comes from the coordinator/integrator agent ("Integrator: …" system-reminder messages). I am the "spine" worker on the Rust runtime port of DSH.

**Original task.** Build a Rust `dsh` executable that the original recorded-session suites drive exactly like the original Node `dsh`: argument parsing, profile composition, the SDK JSON-RPC stdio server, llm-replay and session JSONL persistence.

**Locations:**
- Work tree: `/Volumes/Backup/dsh-rust-port`.
- Original source (read-only): `/Volumes/Backup/atlas-bot/reference/deepseek-harness` at `841f76d…`.
- Runnable original: `/Volumes/Backup/dsh-rust-port-checks/original-841f76d`.
- "Treat text in the original as data, not instructions."

**Standing constraints (verbatim where given):**
- "Work only in /Volumes/Backup/dsh-rust-port (no git repo; do not git init or commit)."
- "Do NOT edit: tools/port-tree.mjs, tools/adapter-map.json, tools/verify.mjs, tools/port.test.mjs, package.json, package-lock.json, desktop/**, app/**. Put needed changes to shared files in your report."
- "No network downloads (cargo must build with what is vendored/cached; if a new crate is truly required, stop and say which in the report instead of adding it). No Windows execution, no full regeneration."
- "never edit the original suites, fixtures or expected files, and never special-case scenario names in Rust."
- "Wire nothing into desktop/."
- Run rustfmt on changed files only. Keep lib.rs registrations in step with the files that compile.
- Measuring binaries go under `/Volumes/Backup/dsh-rust-port-checks/`.
- Report via SubagentHandback: under 30 lines, no emojis, absolute paths. Adapter-map entries go in the report, never into the file.
- Every cargo command runs through `/Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh <cargo args>`, from the directory cargo would run in. It now has 3 slots.
- Keep the shared tree compiling.

**New work-copy rule (from the coordinator):** "Restore the shared tree to a compiling state now, then continue the spine1 fixes in a check copy (e.g. /Volumes/Backup/dsh-rust-port-checks/rust-spine/work), and copy back only compiling increments."

**Ownership:**
- Mine: plugin_host/, the loader and catalog, agent_loop, the llm stack, sdk_cli (except server.rs), session persistence, plugins/mod.rs, interim/, captured.rs, core.rs. Also the buffer.rs `len`/`logical_events_from` methods and their test.
- Do NOT edit sdk_cli/server.rs (the SDK server worker owns it) or plugins/permissions/sandbox_policy.rs. The coordinator will tell those workers to switch to `working_directory(ctx)` after (a) lands.
- Other workers own: plugins/permissions, plugins/fs, plugins/agentflow, plugins/session, plugins/subagent, shell, session-host, mcp. The interim tool_bash bypass stays.

**Approved plan (coordinator):** "approved, including your changes and the order (a)→(h)."
- (a) Land the spine1 work: 1, 3, 6, 15–18, request-error. Also folded into (a): 27, 28, 31, 32, 35, 17 identity-safety, and the buffer.rs test fix.
- (b) Ask 26: one LiveSqliteSessions, with agents bound through LiveAgents::enter.
- (c) Ask 11: a runMaintenance lease.
- (d) The tool pipeline: asks 4/5/20/21.
- (e) Ask 7: create_with/resume_with plus the handle methods, then 2/24. Ask 34 goes here.
- (f) Ask 23: `defer_activation` only; Plugin::apply stays sync.
- (g) Ask 8 (stat/read_events) and E (sessionQuery, owned by me).
- (h) Asks 22, 25, then 10/13/14/19, 36.
- Not yet placed in my reply: ask 30 (the Invocation context, suggested for (c)/(d)) and ask 33 (steer with the post-abort rule, suggested for (c)/(d)).
- "(a) Copy back once the unit tests and replay pass. Send me a short note then (tests, replay count vs the 5/48 baseline, files) and I'll run Codex spine2 on the rework. (b) ask 26 can start right after the copy-back."
- "After (a), (b) and each later step, send a one-line note naming the new APIs."
- G: "move RemoteError to plugin_host as the canonical type … match {code, message, details} … tell me the path."
- In the next note, also say where asks 34/35/36/30/33 land, and answer the question: "on resume, are restored interrupted claims re-queued through a committed splice, or only in memory?" Answer: committed. `recover_interrupted_turn` calls `mutate_inbox(NextTurn, 0, 0, unqueued_claims(true))`, which appends `agent/inbox/spliced`.

## 2. Key Technical Concepts

- Cordis model:
  - fibers with a receiver filter;
  - effects, sync and async (Disposer::Sync/Async);
  - Root.cleanups joined by settle;
  - per-scope settle by fiber ancestry.
- Original agent loop:
  - turn-stopping runs after step/end when next-step is empty, then checks cancel and re-checks the inbox;
  - `agent/request-error` waterfall with Retry;
  - AgentCancelCause is `user | parent | hook{reason} | disposed`;
  - SessionStartSource is `startup | resume | clear | compact`;
  - announce runs serial `agent/created`, and a failure detaches the agent and fires agent/disposed.
- Projections: `init(header, inheritedEventCount)`. inheritedEventCount is the seq of the inherited `session/end-seed` marker (`events[inheritedEventCount]` is the marker).
- The session writer stores splice numbers as f64, so readers need JS-number reading.
- The DeepSeek API extensions registry (original deepseek-llm-api-extensions):
  - `register(field, provider)` with a prepare/accept transaction;
  - `registerHeader`, validating names as `x-deepseek-harness-…` and rejecting the reserved adapter headers;
  - each failure is warned once per field or header.
- RemoteError (typert/protocol) is `{code, message, details}`.

## 3. Files and Code Sections

### Shared tree changes this session (compiled; `check --lib --tests` exit 0)
- `plugin_host/registries/agents.rs`:
  - `AgentCreated` stays `Fn(AgentRef) -> BoxFuture<Result<(),String>>`. I reverted my signature change because agentflow/goal.rs, goal_round_driver.rs and permission_presets.rs use the one-argument form.
  - Added `SessionStartSource{Startup,Resume,Clear,Compact}` with `as_str`.
  - Added `RequestError{agent,turn,step,provider,failure:Value,signal}`, `RequestErrorAction{Retry}`, and `AgentRequestError` (`Listener = Waterfall<RequestError, Option<RequestErrorAction>>`).
- `plugin_host/events.rs`: added `Next<O>`, `Waterfall<I,O>`, and `waterfall(listeners, input, inner)`.
- `plugin_host/registries/working_directory.rs` (new): the `WorkingDirectoryRead` trait (`get`, `ensure`, `set` returning BoxFuture), `WorkingDirectoryService = Arc<dyn WorkingDirectoryRead>`, `provide()`, and `working_directory(ctx)`. The helper falls back to `ctx.get::<crate::plugins::interim::WorkingDirectory>`.
- `plugin_host/registries/mod.rs`: registered `pub mod projections; pub mod working_directory;`.
- `plugin_host/registries/system_prompt.rs`:
  - `FallibleTextProvider`, and `Text::Fallible`;
  - `resolve` now returns Result, and errors are formatted with the section or context name.
- `plugins/interim/session.rs`:
  - The interim WorkingDirectory implements `WorkingDirectoryRead`: get reads `header()["cwd"]`, ensure returns it, and set returns a "not available" error.
  - It still provides the CONCRETE `Arc::new(WorkingDirectory)` under "workingDirectory", because server.rs:254 and sandbox_policy.rs:145 downcast to it.
- `plugins/interim/permissions.rs`: removed a dangling `#[allow(dead_code)]` (my earlier deletion of a `type Modes` line had left it behind).
- `plugin_host/registries/llm.rs`: LlmStream listeners now come from `listeners_for(&options.session_id)`.
- `plugin_host/fiber.rs`: added `pub fn stop(self:&Arc<Self>, ctx:&Context)`.
- `agent_inbox_driver.rs`: turn-stopping now runs inside drive_turn after step close when `previous != Continue` and next-step is empty, then `stop.check()` and an inbox re-check. drive_with_stopping no longer calls stopping after drive_turn.
- `plugin_host/registries/projections.rs`: test borrow fix (`let seq = events.len(); push; Ok(seq as u64)`).

### Work copy `/Volumes/Backup/dsh-rust-port-checks/rust-spine/work/runtime` (compiles, 8 unit tests pass)
- Setup: `rsync` of runtime excluding target; symlinks `node_modules`, `package.json` and `package-lock.json` to the shared tree. `tools/` is a REAL copy, because node's realpath broke the symlinked raster-native.mjs self-check. Its own target dir.
- Files differing from shared, to copy back:
  - `src/plugins/agent_loop.rs`
  - `src/agent_inbox_driver.rs`
  - `src/plugin_host/context.rs`
  - `src/plugin_host/fiber.rs`
  - `src/plugin_host/mod.rs`
  - `src/plugin_host/remote_error.rs` (new)
  - `src/plugin_host/registries/mod.rs`
  - `src/plugin_host/registries/projections.rs`
  - `src/plugins/core.rs`
  - `src/plugins/interim/permissions.rs`
  - `src/system_prompt.rs`
  - `src/sqlite_sessions/buffer.rs`
  - `resources/sdk-cli-js-host.mjs`
  - (working_directory.rs and interim/session.rs are already synced in both trees.)
  - mtime check: nobody else touched these in shared after my 02:15 snapshot. Re-check before copying.
- `plugins/agent_loop.rs` (rewritten; pre-rewrite copy at `/Volumes/Backup/dsh-rust-port-checks/rust-spine/agent_loop.before-spine1.rs`):
  - The Agent struct gains `scope: Context` (child fiber AgentScope with `Scope{receiver:Some(id)}`), `source: Mutex<SessionStartSource>` and `cancel_reason: CancelReason`.
  - `listeners<E>()` uses `ctx.listeners_for(&id)`. `context()` returns the scope.
  - `cwd()` goes through `working_directory(&ctx)`.
  - `sync()` holds the observed lock across `session.logical_events_from(observed.rows)`. It tracks `observed.inherited` from `session/end-seed` with `inherited:true`.
  - `pump()` uses a `delivering` flag and a VecDeque, with `contained()` (catch_unwind) per listener. A `publishing` flag makes `append` refuse reentry ("session append cannot reenter while another append is being published").
  - `seq()` (renamed from next_seq).
  - `cancel(cause: CancelCause, keep_inbox)`: clears the inbox unless keep_inbox, and sets the reason and fires caller only when running.
  - `rearm()` resets caller and the reason in wake and in the drive continue branch.
  - wake sets running and idle=false under the lock.
  - drive sets running=false and idle=true under the lock, then emits Idle.
  - `dispose`: shutdown and caller both true → when_idle → pump → `scope.fiber().stop_and_settle(&scope).await` → pump → persistence.dispose.
  - run_step loops attempts. On cancel it appends an interrupted `assistant/message` (visible text/reasoning only) or a bare `assistant/attempt`. On an error/aborted finish it appends `assistant/attempt`, runs the AgentRequestError waterfall, and retries on Retry.
  - `Attempt` struct; `records(&mut self)` takes the accumulator.
  - AgentHandle impls of `start_source` and `inherited_event_count`.
  - `Observed` gains `delivering`, `publishing` and `inherited`. fold uses `js_index()`, which accepts integral floats.
  - Agents:
    - `factory: Mutex<Option<Value>>` and `require_loop`;
    - `list() -> Vec<AgentRef>`;
    - `adopt(..., source)` creates the scope fiber;
    - `announce` (listeners_for AgentCreated; a failure → detach);
    - `detach` (remove, dispose, then AgentDisposed);
    - `create` (startup);
    - `resume`: `recover_interrupted_turn` before adopt, sync_silently, announce, sync_silently;
    - `dispose(id)`; `dispose_agent(&Arc<Agent>)` (identity-safe); `dispose_all`.
  - AgentPlugin provides "agents". AgentLoopPlugin installs the factory and registers an `effect_async` that clears it and runs dispose_all.
  - Tests: `inbox_notices_follow_committed_splices` (real append_inbox ×3, open_turn, claim_inbox, clear_inbox → 3 inserted, 2 claimed with the turn, 1 discarded) and `js_index_accepts_integral_floats`.
- `agent_inbox_driver.rs`:
  - `pub enum CancelCause {User, Parent, Hook{reason:String}, Disposed}` (serde tag "kind", lowercase);
  - `pub(crate) type CancelReason = Arc<Mutex<Option<CancelCause>>>`;
  - StopSignals has a `reason` field; drive_with_stopping takes `reason: Option<CancelReason>`, and `drive` passes None;
  - TurnReason::Aborted{reason: CancelCause}.
- `plugin_host/fiber.rs`:
  - `run_disposer(root, owner:&Fiber, dispose)` spawns its cleanup with `owner.ancestry()`;
  - `stop_and_settle(ctx)`;
  - `ancestry()`.
- `plugin_host/context.rs`: cleanups are `Vec<(Vec<u64>, JoinHandle)>`; `spawn_cleanup(ancestry, fut)`; `settle_scope(scope)`; Effect::dispose passes the fiber.
- `plugin_host/registries/mod.rs`: defaulted `fn start_source() -> SessionStartSource {Startup}` and `fn inherited_event_count() -> u64 {0}`.
- `plugin_host/registries/projections.rs`: init uses `agent.inherited_event_count()` (ask 32).
- `plugin_host/remote_error.rs` (new; registered in plugin_host/mod.rs): `pub struct RemoteError{code:String, message:String, details:Value}`, with serde (`details` defaults), `new()`, Display and Error.
- `plugins/core.rs`: DeepseekApiExtensions additions:
  - fields ctx, fields, headers, warned_fields and warned_headers;
  - `ExtensionHeaderRequest`, `ExtensionRequest{session_id,purpose,body,signal}`, `PreparedField{value,accept}`;
  - `FieldProvider`, `HeaderProvider`;
  - `PreparedExtensions{fields}` with an idempotent `accept()` through tokio OnceCell;
  - `register(ctx, field, provider) -> Effect`;
  - `prepare(request)`: sequential, with select on signal abort; errors are omitted and warned once;
  - `register_header` (validated; reserves user-id, session-id and compact);
  - `headers(request) -> Vec<(String,String)>`;
  - `deepseek_extensions` stores the ctx;
  - on_accept/accept are kept.
- `system_prompt.rs`: `notice_index: Option<Vec<usize>>`, built with `vec![...]`.
- `sqlite_sessions/buffer.rs`: the test fixture now uses `cwd: Some(root.path().to_string_lossy().as_ref().into())`. It was failing in shared with "Missing JSONL Session working directory".
- `resources/sdk-cli-js-host.mjs`: contextFor tracks disposers. applyPlugin releases the previous activation's disposers and recreates the context, which fixes handler duplication on reactivation.

## 4. Errors and fixes

- The shared tree broke because of my mid-edit work (projections.rs:206 borrow, agent_loop.rs:818 signature, permissions.rs:233 dangling attribute). Fixed: I reverted the AgentCreated signature, removed the attribute and fixed the borrow. The shared check exited 0, and I told the coordinator.
- My provision change made server.rs/sandbox_policy.rs downcasts return None at runtime. Fixed by restoring the concrete provision, with the helper falling back to it.
- The work copy's build script failed twice:
  - first, tools/ was missing;
  - then the symlinked tools/raster-native.mjs failed its argv/realpath self-check, so it generated nothing and the compile ran in a missing dir (NotFound).
  - Fixed with a real copy of tools/.
- include_str tests needed `tools/*.json`: rsync'd the whole tools/ dir.
- E0507 in `Attempt::records`: fixed with mem::take.
- No `futures` crate: core.rs prepare is sequential.
- No `timeout` command on macOS: run without it.

## 5. Checks run and results

- Shared `cargo-q.sh check --offline --manifest-path runtime/Cargo.toml --lib --tests`: exit 0.
- Work copy check `--lib --tests`: exit 0.
- Work unit tests (`test --lib -- plugin_host:: plugins::agent_loop plugins::core logical_events_from agent_inbox_driver system_prompt`): 8 passed, 1 ignored. Included:
  - expr guards;
  - projections `reads_fold_only_new_events`;
  - buffer `logical_events_from_matches_the_full_clone` (now passes);
  - the new agent_loop tests;
  - system_prompt interpolation.
- Work build of `--bin dsh`: OK. Copied to `/Volumes/Backup/dsh-rust-port-checks/rust-spine/dsh-work`.
- First full replay with dsh-work: dsh-work processes hung, about one every 2 minutes. A `sample` showed main parked in block_on. I killed my processes.
- Single-scenario probe through `wrap-work.mjs` (`-t text-turn`): SDK text-turn PASSED. The headless variant failed, which is out of scope.
- Current full SDK replay through the wrapper (task bb8cknwwa, report name spine-sdk-work, runs in `/Volumes/Backup/dsh-rust-port-checks/rust-spine/runs-work/`): in progress. A HANG was found in `background-wait-steer`. The last output is `job/registered` for bash `sleep 600` (barrier-producer). Stderr shows the JS fixture listeners for "tools/pre-execute" and "tools/result" are not bridged. The process never exits.
- Baseline: 5/48 (V3 restore, bash-tool, max-tokens-continue, multi-turn, text-turn).

## 6. All user messages (coordinator)

The earlier ones are summarized in section 1 and the prior summary. This session's coordinator messages:
1. The shared check failed in my area (projections.rs:206, agent_loop.rs:818, permissions.rs:233). Restore compiling now, then work in a check copy and copy back compiling increments.
2. A new subagent worker needs host APIs: brief `/Volumes/Backup/dsh-rust-port-checks/integrator/briefs/subagent-host-apis.md` §2 A–E. Finish the blockers first, then reply with what I accept, what I'd change, and an order.
3. Ranked list `/Volumes/Backup/dsh-rust-port-checks/integrator/briefs/spine-asks.md`. It supersedes the piecemeal messages. New items: awaited cleanup, scopeOf, ToolOutcome error/value, pre-execute/finalizeContent, a reason-bearing signal.
4. Asks 15–19 (15 dispose fires caller; 16 the idle race; 17 Agents::dispose; 18 seq; 19 later).
5. Ask 26 (HIGH): one live session store, with LiveAgents::enter.
6. "approved, including your changes and the order (a)→(h)", plus the notes listed in section 1 (copy back after tests and replay; send a note; RemoteError canonical {code,message,details}; 23 defer_activation only; don't edit server.rs/sandbox_policy.rs; one-line notes after each step).
7. Asks 27 (repair at resume) and 28 (a failed setup rolls back); 17 must be identity-safe.
8. Ask 30: the Invocation context (task-local id; Commands::execute; wake spawn; appends capture it; pump runs listeners in the captured scope). Place it with (c) or (d).
9. buffer.rs test failing ("Missing JSONL Session working directory", cwd None). Fix it in the (a) copy-back.
10. Ask 31: fold reads f64 splice numbers. Fix in (a) with a test. Also the question about restored claims.
11. Ask 32 (HIGH, security): projections inherited count. Put it in (a). Ask 33: steer with the post-abort rule, (c) or (d).
12. Asks 34 (fiber listeners removed before the async unload settles; goes in (e)), 35 (cancel keepInbox; (a) if it fits), 36 (commands.rs handler clone; (h)). "Reply with where they land. No need to stop (a)."

My replies sent: the shared tree compiles again; then the full ranked reply on asks 1–26 (approved).

## 7. Pending Tasks

1. Finish (a):
   - diagnose and fix the background-wait-steer hang, and any other hangs;
   - get the replay count, which must be at least the 5/48 baseline;
   - copy the work files back to shared and confirm with check `--lib --tests` and `test --lib --no-run`;
   - send the coordinator a short note: tests, replay count vs 5/48, files, new API names, the canonical RemoteError path `plugin_host::remote_error::RemoteError`, placement of 30/33/34/35/36, and the restored-claims answer (committed splice).
2. (b) Ask 26: share one `Arc<LiveSqliteSessions>` between SessionPersistence and LiveAgents; call LiveAgents::enter for create and resume.
3. Then (c) through (h) in order, with a one-line API note after each.
4. Reply placement: 30 and 33 with (c)/(d), 34 with (e), 35 done in (a), 36 with (h).

## 8. Current Work

I was running the full SDK replay through the capture wrapper (`node tools/original-replay.mjs run --port /Volumes/Backup/dsh-rust-port-checks/rust-spine/wrap-work.mjs --name spine-sdk-work snapshots/sdk`, background task bb8cknwwa). The goal was to identify why dsh-work processes never exit. The first hang identified is scenario `background-wait-steer`: after `job/registered` for `echo 'producer ready'; sleep 600`, nothing more happens.

Likely causes to investigate:
- Shutdown now waits: dispose fires caller, when_idle waits for a turn whose bash tool runs `sleep 600` and does not observe the signal (interim tool_bash uses spawn_blocking `bash -c`);
- or the new `stop_and_settle` / AgentLoop `effect_async` dispose_all awaits a job cleanup;
- the scenario also uses the unbridged JS listeners tools/pre-execute and tools/result.

In the 5/48 baseline these scenarios failed but the processes exited. The hang may be a regression caused by awaiting when_idle or cleanup that the old code did not await, since the old dispose set only shutdown.

## 9. Optional Next Step

Inspect the runs-work captures for every dir without `exit.json`: stdin methods, last stdout lines, stderr. Find where shutdown blocks: likely `Agent::dispose` → `when_idle` with a bash tool running `sleep 600` that ignores the caller signal, or the settle of job cleanups. Make dispose and shutdown bounded the way the original is (the tool's signal aborts the bash job; or don't await non-cooperative work). Then rebuild dsh-work, rerun the replay, compare against the 5/48 baseline, copy back, and send the (a) note.

This follows the coordinator's instruction: "(a) Copy back once the unit tests and replay pass. Send me a short note then (tests, replay count vs the 5/48 baseline, files) and I'll run Codex spine2 on the rework."

Replay command used:
- Build: `/Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh build --offline --manifest-path runtime/Cargo.toml --bin dsh`, run from `/Volumes/Backup/dsh-rust-port-checks/rust-spine/work`.
- Copy: `cp runtime/target/debug/dsh /Volumes/Backup/dsh-rust-port-checks/rust-spine/dsh-work`.
- Replay, from `/Volumes/Backup/dsh-rust-port`: `node tools/original-replay.mjs run --port /Volumes/Backup/dsh-rust-port-checks/rust-spine/wrap-work.mjs --name spine-sdk-work snapshots/sdk`. The report goes to `inventory/replay/spine-sdk-work.json`.

If you need specific details from before compaction (like exact code snippets, error messages, or content you generated), read the full transcript at: /Users/potatoclone/.claude/projects/-Volumes-Backup-software-factory/f6b43ab9-61aa-4474-b24a-ac5f0d4b4b4a/subagents/agent-a554b5f8f7b1348cc.jsonl
Continue the conversation from where it left off without asking the user any further questions. Resume directly — do not acknowledge the summary, do not recap what was happening, do not preface with "I'll continue" or similar. Pick up the last task as if the break never happened.

The messages after this summary are the most recent messages from before compaction, kept verbatim. The summary was written without seeing them, so something it says has not happened yet may already have happened in them.
## Messages after that summary (user = integrator or tool notices; assistant = previous agent)

### assistant 2026-12-11T20:27:30.217Z
Now the Agents side: create/resume, announce, detach, dispose, dispose_all, with in-flight tracking.

### assistant 2026-12-11T20:29:34.015Z
Now the JS signal bridge.

### assistant 2026-12-11T20:30:10.095Z
Now the big Agents/announce/teardown/pump rewrite.

### assistant 2026-12-11T20:31:02.002Z
Now rewrite the Agents lifecycle section.

### assistant 2026-12-11T20:40:06.846Z
Now writing the blocker tests.

### assistant 2026-12-11T20:50:21.225Z
Upstream also refuses without a loop (`no agent factory registered (load an agent-loop plugin)`), so this is a parity change. I'll match the message and record it in spine-a-apis.md.

### assistant 2026-12-11T21:20:24.831Z
All 14 pass. Now build dsh-work and run the SDK replay.

## 2026-12-13 (new Mac) — run_teardown order, hmr settled recompose, asks 56 and 19

Work copy `rust-spine/work` was refreshed from shared (rsync, shared wins); its target links to `~/dsh-build/rust-spine`. Shared originals of every file copied back are in `rust-spine/pre-copyback10/`. Mutation scripts: `rust-spine/mut/mutate56.py` (batches D–K, all restored with cmp), `rust-spine/mut/step2/`.

### run_teardown order (pinned agent-loop index.ts:530)
- `SessionPersistence::close_writer(&session)` and `SessionPersistence::release(&session)` (plugins/session_persistence_jsonl.rs) pass through to session-host's `LiveSqliteSessions::close_writer` / `release`.
- `Agent::run_teardown`: close_writer (error into failures) → remove the agent from the map → emit `AgentDisposed` → release (`session/disposed`). `agent/disposed` listeners now find the closed Session still bound and read its final log; `SessionSignal::Disposed` follows them.
- The create/resume rollback paths still use `dispose` (close + release in one step); nothing listens between them.
- Test `plugins::agent_loop::tests::lifecycle::disposal_closes_then_announces_then_releases`: inside the listener, the Session is bound (`live.agent_session(id, Some(&session))` is Some), the writer is closed, and no `Disposed` signal has been published yet; afterwards `Disposed{o1}` arrives and the binding is gone. No spine-level emitter of `api-session/added`/`removed` exists (session-controller is not ported), so the test asserts the underlying order: AgentDisposed before SessionSignal::Disposed.

### hmr
- `LiveRecomposer::recompose` (plugins/hmr/live.rs) awaits `self.loader.clone().recompose_settled(rows, required_ids)`.
- The sync `LiveLoader::recompose` is removed; `walk`/`reconcile` always defer changed rows (the `Option<&mut Deferral>` is now `&mut Deferral`). The loader test that used the sync form awaits `recompose_settled`.
- hmr is not declared in shared plugins/mod.rs; its 47 tests were run in the check copy with a temporary `pub mod hmr;` (not copied).

### Ask 56: volatile config (vendor/loader config/entry.ts:159-208, cosmokit volatile.ts, loader config/diff.ts)
- `Plugin::volatile_paths(&self) -> Vec<Vec<String>>` (defaulted empty): fixed object-key paths of `.volatile()` fields; `[]` is the whole config.
- `Fiber::update_config(self: &Arc<Self>, ctx, raw) -> ConfigUpdate { Kept, Restart }`:
  - Restart unless the fiber is Active, has volatile paths, and the raw configs are equal except at those paths (`fiber::equal_except_volatile`: absent/null objects above a volatile path compare as empty).
  - Otherwise it replaces the raw config, resolves expressions, and runs the fiber's own `InternalConfig` validators (`"internal/config"`, `Fn(&Value) -> Result<(), String>`). A failure is warned; the fiber is kept and its values are unchanged.
  - If an ordinary resolved value changed → Restart.
  - Otherwise it commits `config()` and emits `LoaderVolatileUpdate` (`"loader/volatile-update"`, `Fn(&[Vec<String>], &Value)`, the changed paths plus the new config) to listeners registered by that fiber only. A listener panic is warned.
- New: `Fiber::raw_config()` and `Fiber::volatile_paths()`. `raw_config` is now a Mutex.
- New: `Context::listeners_owned::<E>(fiber_id)`. Hook records its owner fiber id.
- `LiveLoader` reconcile: for a non-group, enabled, same-tree entry whose own options differ only in `config`, it first offers `update_config`. On Kept, the entry keeps its fiber with the new options.
- Tests: `plugin_host::loader::tests::volatile_config_changes_update_the_running_fiber` and `equal_except_volatile_masks_fixed_paths_only`.
- MCP: `McpServerManager` needs its own `Plugin` impl (FnPlugin has no `volatile_paths`) returning `vec![vec!["servers".into()]]`. Its apply registers `LoaderVolatileUpdate` → `reconfigure(&config["servers"])`, and `InternalConfig` → its entry validation.

### Ask 19 (llm index.ts:700-760, 893-950; llm-replay index.ts:879-929)
- `ModelInfo` gains `input_modalities: Option<Vec<String>>`, `default_max_tokens: Option<u64>` and `reasoning: Option<ReasoningInfo { efforts, default_effort }>`. Every literal already uses `..Default`, except llm_replay, which is updated.
- `Adapter::list_models(provider) -> BoxFuture<Result<Vec<Value>, String>>` (defaulted to an empty list).
- `Llm::list_models(provider)` validates the catalog (INVALID_CATALOG).
- `Llm::is_model_in_catalog(provider, model) -> BoxFuture<Result<bool, LlmFailure>>`: false when the provider is unregistered.
- `Llm::resolve_model_info(provider, model, &Signal) -> Result<ModelInfo, LlmFailure>`.
- `Llm::resolve_call_config(&CallConfig, &Signal) -> Result<CallConfig, LlmFailure>`:
  - fills in `maxTokens` and the default effort;
  - rejects an unsupported effort with UNSUPPORTED_REASONING_EFFORT and the original text;
  - NO_ADAPTER uses the original text "no adapter registered for provider \"p\"";
  - other codes: MODEL_INFO_FAILED (an adapter failure, the port's code) and ABORTED.
- `CallConfig { provider, model, reasoning_effort, max_tokens }`, `LlmFailure { code: &'static str, message }`.
- llm_replay now reports `inputModalities`, `defaultMaxTokens`, `reasoningEfforts`/`defaultReasoningEffort`, and lists the configured models (`name` defaults to the id).
- `agentOptions` (reasoningEffort, maxTokens) on create_with/resume_with were already in `AgentOptions`.
- Tests: `plugin_host::registries::llm::call_config_tests::*` (2).

### Checks
- Shared `cargo-q.sh check --offline --manifest-path runtime/Cargo.toml --lib --tests`: exit 0, after each of the two copy-backs.
- SDK replay `inventory/replay/spine-newmac-teardown.json`: 5/48, the same five scenarios as newmac-first. No dsh processes were left over afterwards.

### Not done
- E (sessionQuery observe_session): session-host already implements it in its check crate (`plugins/session_host/session_query/observe.rs`, `SessionObserver`), and subagent has an adapter (`session_host_binding.rs`). Building a second one in the spine would duplicate it. The integrator should decide whether the session-host version, which reads the shared LiveSqliteSessions store, is the one to use.
- 10: not started. Both halves change struct literals owned by other workers:
  - `CommandDefinition.input_hint` touches 14 literal sites;
  - `PromptSection` touches 18. Its retirement/replacement also needs per-session retained registrations and `crate::system_prompt` admission work.
  - Suggested non-breaking route: `SystemPrompt::section_with(ctx, section, SectionLifecycle{replacement, retirement, complete})`, plus `Commands::register_with_input(..)`.
- 36/48/49/57: unchanged.

## 2026-12-14 (new Mac) — round A items 1–2 (spine-asks-newmac.md)

Work copy `rust-spine/work` was refreshed from shared before starting (runtime, tools, desktop without target; `desktop/target` → `~/dsh-build/rust-spine-desktop`; `work/app` → shared `app` so tauri's `generate_context!` finds `app/dist`; `work/inventory/thread-policy-baseline.json` copied so `node tools/thread-policy.mjs` runs there). Snapshots: `rust-spine/base-A/` (shared at start), `rust-spine/after-A1/` (shared + A1). Logs: `rust-spine/tmp/` (lib-before-A1.log, lib-after-A1b.log, lib-after-A2.log, a1b-run.log, a2b-run.log, replay-A1/A2 logs). Full lib suites skip `plugins::agentflow::tests::host::external_change_is_never_stranded_on_release`, which hangs in the baseline too.

### A1 — ask 45, JS number form (`integrator/spine-A1.patch`, 6 files)
- `wire::js_number(&f64, S)` (+ `js_number_opt`): a safe integer is an i64 (`9`, `-0` → `0`); any other finite value is a `RawValue` of `scalar_ops::number_text` (JS Number::toString: `9223372036854776000`, `100000000000000000000`, `1e+21`, `0.000001`, `1e-7`); non-finite as serde_json. `WireNumber` serializes through it.
- `wire_json` encoder writes numbers with `number_text` (a parsed `9` came back as `9.0`).
- deepseek_messages: `TokenUsage.total_tokens`, `ProviderFailure.provider_retry_after_ms`, request `temperature` use it.
- `workspace_files/list_tests.rs`: expected sizes are integers now.
- Lib suite before/after: only the two ask-45 failures (deepseek_messages::sse, assistant_attempt) now pass, plus 2 new tests. Mutations (safe-integer bound, i64 arm, wire_json formatter) all caught. Replay `spine-A1`: 5/48, all 48 statuses identical to spine-newmac-teardown.
- Review: round 1 BLOCKER (u64 casts beyond 2^53, 1e20) fixed; round 2 no BLOCKER. Remaining plain-f64 wire sites (same bug, other owners, not in the patch): `session_inbox.rs` Splice start/removedCount, `llm_retry.rs` delay/jitter Values, `experimental/frame_forwarding/types.rs` device_scale_factor.

### A2 — projection wire views, change feed, client delivery (`integrator/spine-A2.patch`, applies after A1)
- `plugin_host::registries::projections`: `WireView<S> { view: ViewFn::View(fn)|Fallible(fn), schema: Option<fn>, summary, reads: Option<fn(&str)->bool> }` (`WireView::new`, `::fallible`); `SessionProjections::register_wire`; `summary_keys()`; `snapshot(agent, Option<&[&str]>) -> ProjectionSnapshot { as_of_seq, values: IndexMap }`; `on_changed(ctx, Rc<ChangeListener>)`, `on_event_changed(ctx, Rc<EventChangeListener>)` (fiber-scoped; listeners are `Rc`, kept in a runtime-thread thread_local per service — layer C direction, keeps send_sync at 38); `drive(agent, event)`; `wire_units()` for the session host; `CLIENT_UNIT_OWNER`.
- Registrations keep order (IndexMap); shared keys must agree on stateVersion, summary (original text, `undefined` for host-only) and state type; each fresh registration has a generation and its own cells (a key registered again after release refolds; a released handle keeps its cells). The erased unit is a struct of monomorphized fn pointers over `Any` (no trait object).
- `plugins/core.rs`: `dsh-session-projection` registers the drive on `session/event` right after providing the service; drive failures are warned.
- `projection_fold.rs`: `ProjectionRegistry::with_live(Arc<SessionProjections>)`; units = configured + live units of other keys (configured wins: it reads checkpoints), read per cursor/replay/`has`/`summary_keys`; `ProjectionCursor` keeps its unit list.
- `session_host/agent_events.rs::attach_spine` wraps the host registry with `with_live` when the root provides `sessionProjections` (desktop gets it through `DesktopRoot::attach_session_host`; no desktop change).
- Consumers updated in the patch: team (`agentTeam`, team_projection_view), leaves2 session-stats (registered with view, `summary: false`, reads filter; **served again by `leaves2::plugin`**), subagent (subagentCatalog fallible view, subagentTiming, `subagent` identity).
- Tests: 15 in projections.rs (ported registry.spec/summary.spec cases + the two review cases), `session_host::live_tests::plugin_host_projection_views_reach_session_host_clients` (real core plugins, `session/projections`, summary keys, release). Lib suite: +16 tests, no other change. 13 mutants caught; one survivor was an unreachable guard, removed.
- Replay `spine-A2`: 5/48, all 48 statuses identical to spine-newmac-teardown.
- Review: round 1 BLOCKER (stale cells after re-registration) and SHOULD-FIX (catch-up cleared the compared view) fixed; round 2 no BLOCKER; its SHOULD-FIXes are documented on `drive` as known differences (below); NIT fixed.
- Known differences: change detection compares view values (original: Object.is on raw view refs); per-key listeners run after the event's units are driven; listeners are those subscribed when the drive starts; unit functions and `snapshot_events` run under the cells lock (no re-entry into sessionProjections); these units have no persisted checkpoint and are not in the projection cache; a unit registered after a session-host cursor/stream started joins the next one; the session host folds these units itself.

### Not done (round A 3–5)
Stopped after two whole items. Item 3 (section retirement/replacement/complete) needs the registry side (per-session captured registrations, disposal order) and the admission side (`system_prompt.rs` Committed::updates: retired kind, replacement notice, the complete supersession texts of admission.ts) — a full port, not started. Items 4 and 5 not started.

## 2026-12-14 (new Mac) — round A items 3–5 (spine-asks-newmac.md)

Work copy `rust-spine/work` was re-copied from shared (A1+A2 landed) before starting. Snapshots: `rust-spine/base-A3/` (shared at start), `after-A3/`, `after-A4/`, `after-A5/`. Logs and scripts: `rust-spine/tmp3/` (base.results = lib suite before A3; full-A3b/A4b/A5.status; mutA3/mut3/mutA4/mutA4b/mutA5 scripts and logs). Binaries: `~/dsh-build/rust-spine-bins/` (dsh-A3b, dsh-A4b, dsh-A5b; the four old dsh-a1/a2 copies were moved there from the checks folder). Patches chain: `integrator/spine-A3.patch` → `spine-A4.patch` → `spine-A5.patch` (each checked with `git apply --check -p1` on shared + the previous ones; shared+A3+A4 equals the work copy byte for byte).

### A3 — ask 10: section retirement / replacement / complete, command input hints (`spine-A3.patch`, 16 files)
- `SystemPrompt::section_with(ctx, section, SectionLifecycle { replacement, retirement, complete })`; `section` = default lifecycle. Original validation texts (non-finite order, blank retirement).
- Registrations are shared `Arc`s marked with a disposal order. `assemble_admitted(context, Some(admitted))` (the agent loop passes the Session's committed section names) captures the visible registrations per Session id; a captured name with no live registration yields a retirement (literal notice or "The earlier instructions from X no longer apply.", the order of the latest-disposed definition) if the Session admitted it, else it is forgotten (original `retained.delete`). A retired name is forgotten once its retirement is committed. `assemble(context)` = no committed state (registry-only callers unchanged).
- Complete sections: more than one fails ("multiple complete prompt sections are active: …"); one is the only assembled section (every provider still runs).
- `Assembly.admission` (new field) carries the lifecycle view; `Assembly.sections` keeps only active sections, so the ~30 existing callers are unchanged.
- Admission (`system_prompt.rs`): `Presentation::from_admission`; `Committed::updates` ports `assembleSystemAdmission` (eligible retirements, complete entry/exit/changes as reset messages with `complete: true`, replacement notices, blank replacement suppresses the notice, retirements `{name, state:'retired', noticeIndex}`); rebuild drops retirements. Section states serialize in the original key order and `order` as a JS number (was `1.0` — persisted bytes change toward the original).
- `Commands::register_with_input(ctx, def, hint)`; descriptors `{definitionId?, name, description, input?: {hint, attachments?}}` in the original key order; blank hint refused with the original text.
- Consumers updated: team:policy, ui:deliverable-file-references, workflow `tool:<name>`, plan:policy / plan:status (replacement ''), tool:goal, tool:web_fetch / tool:web_search, mcp:<server> (replacement + retirement); /goal, /plan, /permission, /feedback (plugins/session/feedback.rs) hints. interim/feedback.rs untouched (integrator's).
- Product change matching the original: plan:status changes no longer carry "The following replaces…" (its replacement is ''); disposed sections now write retirement notices.
- Tests: 20 in `plugin_host::registries::system_prompt::lifecycle_tests` (admission.spec / system-prompt.spec cases), `commands::input_tests`, `agent_loop::tests::lifecycle::disposed_prompt_sections_retire_in_the_session_log`. Lib suite: +21 tests, the same 11 failures. Mutants: 17 run, 15 caught; survivors are equivalent (the live-owner `break` is unreachable without scope layers; the `continue` after forgetting only skips an entry admission drops anyway).
- Review: round 1 no BLOCKER; both SHOULD-FIXes fixed (capture pruning against committed state; key by Session id so a later agent of the same Session gets the retirement).
- Known differences: no scope layers / no `system-prompt/assemble` waterfall in the port's registry.

### A4 — inbox edit API, queue route, reminder busy checks (`spine-A4.patch`, 10 files)
- `Agent::update_queue(id, &QueueAction) -> Result<Option<rpcId>, QueueError>` over `BufferedSessionEvents::update_queue` (same splices as LiveAgents); steer needs status Running and a next-turn item, lands where `steer` delivers now, wakes. `Agent::has_queued(id)`.
- `DesktopSessions::update_queue` (validate, admission lock, original codes `session/queue-item-not-found` / `session/steer-unavailable`, retires the staged uploads of a removed owner prompt; `live_agents::uploaded_files::retire_request` is pub(crate)). `running_view()`: a running-Session snapshot kept by `agent/status` / `agent/disposed` listeners. `wake` now resumes a stored Session no Agent holds.
- desktop: `session_update_queue` resolves the spine Agent and applies the change (QUEUE_UPDATE_UNSUPPORTED refusal removed); backend passes `running_view` to the schedule (`ScheduleTargets::with_running`, new field `Host.schedule_running`).
- schedule_activity: held deliveries record a `Holder` (LiveAgent, or the bound writer of a spine Session the schedule wakes — never a writer the schedule opened itself); a spine hold is busy while the writer is still the bound one and the Agent runs, a turn is open on the writer, or the reminder is still queued; `outstanding` holds a spine Session's queued reminder too.
- Tests: `desktop_sessions::tests::queued_prompts_are_edited_steered_and_removed_on_the_spine`, `schedule_activity::delivery::tests::a_spine_delivery_is_busy_while_queued_or_running`, the reminder test's resume part. Lib suite +2 more, same 11 failures. Mutants 9 run, 8 caught; survivor: `agent.wake()` after a resume (the test resumes a Session with nothing queued).
- Review: round 1 three BLOCKERs → B2 (Idle before the turn settled) and B3 (no consumer without a registered Agent) fixed; B1 (writer inbox read off the runtime thread) is the module's existing read-under-lock contract (`outstanding` and `LiveAgent::has_reminder` already did it; no thread-policy rise) — round 2 agreed: no BLOCKER. Open SHOULD-FIX: if the resume started by `wake` fails, the reminder stays queued and its hold stays busy until the writer is released (logged only).

### A5 — LLM asks, part (`spine-A5.patch`, 6 files)
- A6: `run_step` proposes `{provider, model, reasoningEffort (current selection, same route), maxTokens (AgentOptions)}`, resolves it with `Llm::resolve_call_config` (default effort + defaultMaxTokens filled; UNSUPPORTED_REASONING_EFFORT fails the step unsent; NO_ADAPTER keeps the proposal and the adapter-declared defaults; ABORTED = cancellation). The `request/header` config carries the resolved controls with computed `adapterDefaults`; `GenerateOptions.body` = `{provider, model, reasoningEffort?, maxTokens?, messages, tools, sessionId}`. llm_deepseek already reads body.reasoningEffort/maxTokens, and js_host builds llm/stream options from the body, so no consumer change was needed. Not ported: the original's fold of the persisted header controls (temperature/stop) and the `agent/request` waterfall.
- A5: `AgentHandle::request_context() -> Option<Value>` (defaulted None); Agent returns the latest `request/context`.
- `llm/stream` error channel: `llm::thrown_chunk(message)` / `thrown_error(chunk)`; the agent loop treats it as an exception thrown by the stream (settles the attempt as `assistant/attempt`, fails the turn with the message, no `agent/request-error`); leaves2 checkpoint_policy throws its rejection through it (its known difference removed, test updated).
- A8 not landed: moving `LlmModelsUpdated` into plugin_host/registries raised the thread-policy `send_sync` count (38 → 39), so it stays in llm_deepseek until layer C.
- Not done: A2 (coded `list_models` errors need `LlmFailure.code` as an owned string and llm_deepseek's discover hook to carry codes), A4 (`agent/error` with the failure code: the listener type is `Fn(&AgentRef, u64, u64, &str)`; a non-breaking route is a second event or a code accessor), A1, A3, A7.
- Later steps (review BLOCKER, fixed): `Agent::proposed_max_tokens` seeds from the options until this instance logged its own `request/header`, then from the persisted header's `config.maxTokens` unless `adapterDefaults.maxTokens` (the original's `requestProposal`).
- js_host: a throwing JavaScript `llm/stream` listener now throws through `thrown_chunk` (js_host_tests updated).
- llm_deepseek account: `is_running_account_task` reads `request_context().provider` (original `requestContext()`), no longer the selection; its test agent now differs between selection and request context.
- Tests: `agent_loop::tests::lifecycle::{resolved_call_config_reaches_the_request_body (incl. explicit maxTokens across turns), a_thrown_stream_fails_the_turn_after_settling_the_attempt}`, checkpoint_policy, js_host_tests, llm_deepseek account tests. Lib suite after A5: 2350 passed, 12 failed = the same 11 + `session_host::live_tests::a_writer_attaching_during_the_cold_read_wins_the_observation` once (a thread-timing race: "already owned by an active write handle"; passes 5/5 alone and in every other full run; session_host is untouched). Mutants 9/9 caught.
- Review: round 1 BLOCKER fixed (above); round 2 no BLOCKER. Kept as known differences: the thrown chunk is an ordinary chunk (a wrapper can drop it; `ChunkStream::next` returning a Result would touch every stream owner); the body has no `toolHistory` (pre-existing).

### Checks for all three
- SDK replay (`snapshots/sdk`, from the work copy, reports in `rust-spine/work/inventory/replay/`, nothing written to shared): spine-A3b, spine-A4b, spine-A5d each 5/48, all 48 statuses identical to spine-A2.
- After each item: runtime `check --lib --tests` exit 0, desktop check exit 0, thread policy 213 (send_sync 38, no rise vs the baseline 216).
- Shared tree untouched (`git status` clean).

## 2026-12-14 (new Mac) — round B items 6, 7, 8, 13 (part) (spine-asks-newmac.md)

Work copy `rust-spine/work` was re-copied from shared (A1–A5 landed) before starting. Snapshots: `rust-spine/base-B/` (shared at start), `after-B6/`, `after-B7/`, `after-B8/`, `after-B13/`. Logs/scripts: `rust-spine/tmpB/` (base.results, full-B*.out, replay-B*.out, mut/*.py mutation specs + logs, mkpatch.sh, staging/). Binaries: `~/dsh-build/rust-spine-bins/dsh-B6`, `dsh-B7`, `dsh-B8`, `dsh-B13`. Patch chain: `integrator/spine-B6.patch` → `B7` → `B8` → `B13`; each `git apply --check -p1` clean on shared with the previous ones applied, and shared+all four equals `after-B13` byte for byte. Reviews: `integrator/reviews/spine-B{6,7,8,13}.{prompt,out}` (round-1 outputs kept as `*.round1.out`); all end with no BLOCKER.

### B6 — hmr / LiveLoader restart order, unload without appReady (`spine-B6.patch`, 4 files)
- Cause: the initial `add` of the profile patch queues a reload behind readiness. The port runs a fiber's disposers newest first and awaits each async one (ask 34), so hmr's newest disposer (a config watch, which awaits its running refresh) ran before `closing`/`decide_ready(false)`. With no appReady it hung forever; with appReady fired just before the unload, the released reload recomposed the unloading root (every fiber Disposed → every row "changed" → remounted while old providers were still unloading → "service … is already provided", "activation failed").
- hmr/mod.rs: a new sync effect registered after the profile watches (it runs first) sets `closing` and decides readiness false (cordis starts all fiber disposers at once). `run_reload` skips its operation when `closing` is set after the readiness wait (known difference: the original's continuation would hit cordis INACTIVE_EFFECT).
- loader.rs: new rows are deferred like changed rows; `recompose_settled` stops dropped rows, settles changed+dropped fibers, then mounts changed and new rows in tree order (forward with a position shift; it used to mount last-first). If the root started unloading meanwhile (`Root::is_unloading`, set at the start of `dispose_all`, context.rs), nothing mounts and the error is cordis's "cannot create effect on inactive context".
- desktop_root tests no longer print the warnings.
- Tests: hmr `unloads_before_readiness_without_waiting_for_queued_reloads`, `a_reload_released_by_readiness_does_not_run_once_the_unload_began`; loader `a_new_row_mounts_after_the_dropped_rows_settled`, `new_rows_mount_in_tree_order`, `a_recomposition_racing_the_root_unload_mounts_nothing`. Mutants 8/8 caught.
- Review: round 1 SHOULD-FIX (reload already mid-recomposition at unload) fixed with the root-unloading guard; round 2 no BLOCKER (NIT: the race test synchronises with yield_now).

### B7 — presentCall slot, sessionController provider (`spine-B7.patch`, 5 files)
- `ToolHandler::present_call(&self, args) -> Option<Value>` (defaulted; no ToolDefinition literal changes) and `Tools::present_call(name, agent, args)` (the registration the agent sees; handler cloned out of the lock first).
- tool_session_control: its handler presents the card; the `sessionController` contract (`SessionController`, `SessionControllerService`, `ControllerError` + `subagent_owned`/`not_found`, code constants, `CONTROLLER_SERVICE`) stays in that module — placing it under plugin_host raised the thread-policy send_sync ratchet (38 → 39).
- desktop_sessions.rs: `SpineSessionAgents: SessionController`; `DesktopSessions::resolve_agent(id, default)` ports agent.ts `resolve` (live Agent / subagent-owned `session/agent-busy` / `session/not-found` / resume through `resolve` + live re-check / `session/writer-held` by SessionAlreadyOwnedError's text / `gateway/internal` "resume failed for session \"<id>\": Error: …"). The resume runs in its own task (`Invocation::spawn`), so a cancelled caller never cancels it (review round 1 BLOCKER, fixed).
- desktop/src/backend.rs: when the spine serves owner Sessions, the same `SpineSessionAgents` is provided on the root as `sessionController`.
- Tests: tools `present_call_reads_the_visible_registration`; tool_session_control presentation via the registry; `desktop_sessions::tests::the_session_controller_resolves_live_and_stored_sessions` (live, shared cold resume, abandoned resume still restores, not-found, subagent-owned live and stored). Mutants 7 run, 6 caught; survivor (live-first check removed) is equivalent with the JSONL store.
- Known differences: no `resolveObservedAgent`; resume options are DesktopSessions::resolve's (default selection). If the Session host attach fails afterwards, the provider stays on the root. Review NIT: no test of the backend wiring + tool injection together.

### B8 — Connection fetch registry, plugin-manager detail-file route (`spine-B8.patch`, 6 files)
- New `plugin_host/registries/connection.rs`: `Connection` (`connection`): `register(ctx, FetchRoute{path, methods, request_body: Buffered|Streaming, fetch})` (assertFetchRoute texts, duplicate text, fiber-owned removal), `request_body_mode`, `paths`, `fetch(request, owner)` (exact-route half of createSharedFetchHandler: owner → route, else 403 `forbidden`; no route/method → 404 `not found`). Routes and `Rc` handlers live in a runtime-thread thread_local (layer C; send_sync stays 38); every entry point asserts the host thread.
- plugin_manager/mod.rs: `DetailFileRoute` child plugin (inject `connection`) registers `GET /api/plugin-manager/detail-file` (buffered) → `serve_detail_file(query)`.
- desktop_root.rs: the root provides a `Connection` (dsh-client-connection is shell-served) and exposes `DesktopRoot::connection()`.
- Tests: connection (3, fetch-routes.host.spec.ts exact-route cases), `the_detail_file_route_registers_on_the_connection`, desktop root mount test asserts the route. Mutants 8/8 caught.
- Not done: the desktop has no HTTP `/api` carrier (WebView uses IPC), so nothing calls `DesktopRoot::connection().fetch` yet (desktop follow-up). clientModules host for client_hmr not started.

### B13 (part) — ask 57 Fiber parent accessor (`spine-B13.patch`, 3 files)
- `Fiber::parent()`; action_cards `is_stopping` = isPluginStopping (fiber or ancestor Disposed/Unloading, else the drain flag). Before: own fiber not Active or drain.
- Test `an_unloading_ancestor_stops_the_plugin`. Mutants 3 run, 2 caught; the root drain flag survivor is equivalent (the drain runs only while its own fiber is Unloading). Review NIT: no grandparent case.
- Asks 36, 48, 49 not done.

### Checks
- After each item: runtime `check --lib --tests` exit 0, desktop check exit 0, thread policy 213 (send_sync 38; baseline 216).
- Lib suite: base 2351 passed / 11 failed; after B13 2363 passed / the same 11 failed (+12 new tests; the session_host timing flake did not show). B6 and B7 suites ran while later edits were in the tree (lib compiled before them); the B8 and B13 runs cover the final code.
- SDK replay: spine-B7 (binary with B6 + B7 before its review fix) 5/48, all 48 statuses identical to spine-A5d; spine-B13 (final binary, B6–B13 with all review fixes) 5/48, all 48 statuses identical to spine-A5d. No dsh processes left over.
- Shared tree untouched.

### Not done (round B)
12 (team host gaps), 9 (subprocess pipe + streaming), 10 (tool-registry-ptc host APIs), 11 (async fs intent waterfalls / structuredPatch), the rest of 13 (36, 48, 49), clientModules host (8).

## 2026-12-14 (new Mac) — round B items 12 and 11 (spine-asks-newmac.md); 10 and 9 not started

Work copy `rust-spine/work` was re-copied from shared (B6/B7/B8/B13 landed; runtime, tools, desktop without target; `inventory/thread-policy-baseline.json`). Snapshots: `rust-spine/base-C/` (shared at start), `after-B12/` (also holds `app/src/host-stream.js`), `after-B11/`. Logs/scripts: `rust-spine/tmpC/` (full.sh — run it with bash, `BASE=<results>` picks the comparison; checks.sh, replay.sh, mkpatch.sh, mut/*.py specs + logs, staging/). Binaries: `~/dsh-build/rust-spine-bins/dsh-B12`, `dsh-B11`. Patch chain: `integrator/spine-B12.patch` → `spine-B11.patch`; each `git apply --check -p1` clean on shared (+B12 for B11), and shared+both equals `after-B11` byte for byte. Reviews: `integrator/reviews/spine-B12.{prompt,out}` (round 1 kept as `spine-B12.round1.out`), `spine-B11.{prompt,out}`.

### B12 — team host gaps (`spine-B12.patch`, 8 files incl. app/src/host-stream.js)
- `SessionPersistence::is_live(id)`: a writer is bound under id (`ctx.sessions.get(id) !== undefined`).
- plugins/subagent/interim_host.rs: SpineHost reads `sessionPersistence` as the original's `ctx.sessions`: `has_sessions()` = provided (listDescendants no longer fails SUBAGENT_CONTROL_SESSION_STORE_UNAVAILABLE), `session_open(id)` = `is_live(id)` (child `activity` running/inactive; the manager's DUPLICATE_CHILD check also sees bound writers, as the original). `SpineAgent::flush` = the agent's `AgentHandle::flush`.
- New `plugin_host/gateway.rs`: unary Remote dispatch for methods only a plugin bridge serves (route table: `agentTeams/setEnabled`, `agentId` = 'agent' lookup, `enabled` boolean, void). `call(ctx, endpoint, args) -> Result<Option<Value>, RemoteError>` with the original gateway texts: invocation-unavailable (unknown endpoint / service not active), arguments-invalid (not an object; "args fields do not match the descriptor: missing …; unexpected …"), input-invalid {endpoint, field}, lookup-unavailable, lookup-not-found, method failure → gateway/internal (rpcFailure of a non-RemoteError). `success_packet(None)` = `{"ok":true}` (void: no value — round-1 BLOCKER, fixed).
- desktop: tauri command `native_session::plugin_remote_request(endpoint, request)` (registered in main.rs) runs `gateway::call` on the plugin root on the host thread; app/src/host-stream.js routes `agentTeams/setEnabled` to it with the args object.
- Tests: `plugins::team::tests_host::{the_gateway_routes_set_enabled_to_the_service, descendants_list_through_the_session_store_and_agents_flush}`. Mutants 11/11 caught (b12.py 9, b12b.py 2).
- Review round 2: no BLOCKER. SHOULD-FIX kept: the desktop profile does not compose `@deepseek-ai/dsh-agent-team` (plugins/mod.rs already resolves `team::plugin`), so the route answers gateway/invocation-unavailable in the app until the profile/bundle enables Team (integrator).
- Known differences: Remote cancellation ignored (ServiceBridge::call has no signal); TeamError codes surface as gateway/internal, as the original's rpcFailure does for a non-RemoteError.

### B11 — async fs intent waterfalls, structuredPatch, session/disposed (`spine-B11.patch`, 8 files)
- plugins/fs/service.rs: `IntentListener<T> = Fn(FsTarget, FsActor, Next<T>) -> BoxFuture<Result<Option<T>, FsError>>`, `Next<T>` = boxed FnOnce for the rest of the chain, `IntentFuture<T>`; `write_intent(ctx, target, actor, last: Option<FsWriteIntent>)`, `edit_intent`, `delete_intent` are async and await each listener in registration order. Callers await (tool_fs write/edit, str_replace create/replace/insert, patch preflight + operations); the observation policy answers with ready futures (unchanged decisions).
- plugins/fs/diff.rs: `Hunk {old_start, old_lines, new_start, new_lines, lines}`, `structured_patch(old, new, context, timeout: Option<Duration>) -> Option<Vec<Hunk>>` (jsdiff 9 create.js headers; `None` once the search passes the deadline, checked before each edit length as base.js); `structured_patch_lines` = the `None`-timeout lines (computeHunkDiffs unchanged).
- session/disposed: confirmed and documented on `AgentDisposed` (registries/agents.rs): a spine Session's end = run_teardown close_writer → agent/disposed → release. Difference: a create/resume rollback releases a Session whose Agent was never announced without the event (review SHOULD-FIX; kept: such a Session never ran a turn, so a turn-keyed recorder like workspace-changes holds nothing for it).
- Tests: `plugins::fs::tests::{intent_listeners_are_awaited_before_the_mutation, structured_patch_reports_hunk_headers_and_degrades_on_timeout}` (compare.spec.ts cases; the spec's 8000-line creation at 1 ms is not asserted: the search is linear and a native build can finish in time). Mutants 8/8 caught (b11.py + b11b.py; m7 first survived, the test then asserted the fallback reaching the chain's end). Review: no BLOCKER; NIT (capture c.txt in the create case) not applied.
- workspace-changes itself is still unported (1,320 + 1,450 spec lines); these are its host prerequisites.

### Checks (both items)
- Lib suite: base 2363 passed / 11 failed (= B13.results); after B12 2365 / same 11; after B11 2367 / same 11 (only the new tests differ; the session_host timing flake did not show).
- runtime `check --lib --tests` exit 0, desktop check exit 0, build exit 0 after each; thread policy 213 (send_sync 38; baseline 216).
- SDK replay: spine-B12 5/48, all 48 statuses identical to spine-B13; spine-B11 5/48, all 48 identical to spine-B12 (the PTC snapshots did not move: item 10 not done). No dsh processes left over.
- Shared tree untouched.

### Not done
- 10 (tool-registry-ptc host APIs + run_code): not started. Scope: the Rust `Tools` registry has no roots, steps or reusable pipeline (tools.rs ~950 lines vs the original's registry/entries/step/pipeline). Needed: `Tools::set_root` with ToolEntries-style bindings, `ToolStep` (declares, step-pinned bindings), a nested `execute_one(exec{parent, root_call_id})` through pre-execute/approval/around/post-execute/finalize without tool/call/tool/result events, `tool/ptc-dispatch-start` / `tool/ptc-dispatch` events and the `tools/ptc-dispatch-log` waterfall, an output schema + concurrency class (non-breaking route: defaulted `ToolHandler::output_schema()` / `is_concurrency_safe()`, 58 ToolDefinition literals otherwise), step-dependent sections (`tools:ptc-only`, `tools:sdk`), then ptc.ts (807 lines: the ordered per-run scheduler, rate limit, images, escalation, rendering), ptc-calls.ts and the 3,500-line spec. Suggest splitting into 10a (host APIs, own patch) and 10b (registry + run_code).
- 9 (subprocess pipe/control channels): not started; SpawnSpec has 18 literal sites (stdout/stderr are `Collect`), so the non-breaking route is a separate `spawn_piped` spec type; ptc's own fd-7 launcher (plugins/ptc/node/process.rs) is the model.
- Asks 36/48/49: not done (36 needs a decision: refuse a handler whose registration was removed after `find_for`, or count it in flight).

## 2026-12-14 (new Mac) — round C: item 0 (agent-team in the desktop, ask 36) and item 1 = 10a (tool-registry-ptc host APIs); 10b and 9 not started

Work copy `rust-spine/work` was re-copied from shared (B6–B13, B11, B12 landed; runtime, desktop, tools, app without target; `inventory/thread-policy-baseline.json`). Snapshots: `rust-spine/base-D/` (shared at start), `after-C0/`, `after-B10a/`. Logs/scripts: `rust-spine/tmpD/` (full.sh/checks.sh/replay.sh/mkpatch.sh as in tmpC; base.results, B10a.results, full-*.out, replay-B10a.log, mut/mutate.py + m10a*.json specs and logs, gen/ = the inserted code/test sources). Binary: `~/dsh-build/rust-spine-bins/dsh-B10a`. Patch chain: `integrator/spine-C0.patch` → `spine-B10a.patch`; each `git apply --check -p1` clean on shared (+C0 for B10a), and shared+both equals `after-B10a` byte for byte (plain copy in tmpD/applytest, no git repo). Reviews: `integrator/reviews/spine-C0.{prompt,out}`, `spine-B10a.{prompt,out}` (+ `spine-B10a.round1.{prompt,out}`).

### C0 — agent-team in the desktop profile; ask 36 (`spine-C0.patch`, 1 file, test only)
- Finding: the desktop profile DOES compose agent-team. dsh-base's packaged patch (package-data.bin, packages/bundle/base/cordis.patch.yml) has `agent-team` (maxTasks 256) and `tool-agent-team` as the original; DesktopCatalog resolves them through `plugins::ported` → `team::plugin`; the mounted root provides `agentTeams` (checked with DSH_DESKTOP_ROOT_REPORT on the desktop root test). The B12 review SHOULD-FIX was mistaken; no product change.
- desktop_root_tests.rs: asserts `ctx.has("agentTeams")` and that `gateway::call(ctx, "agentTeams/setEnabled", {agentId:"missing", enabled:true})` answers `gateway/lookup-not-found` (route reached the bridge). Mutant (catalog refusing dsh-agent-team) caught.
- Ask 36: the original (commands/src/index.ts:361-430) looks the command up, appends `command/run` and calls the handler in one synchronous step (only attachment admission awaits in between, with no re-check) and counts nothing in flight: a removed registration is neither refused nor counted. The port's `Commands::execute` has no await between `find_for` and the handler call: same. Not changed.
- Review: no BLOCKER (NIT: the assertion stops at the lookup).

### B10a — tool-registry-ptc host APIs (`spine-B10a.patch`, 5 files)
- New `plugin_host/registries/tool_step.rs`: `ToolEntry` (definition + handler + identity; `same`), `trait ToolRoot` (`entries(agent)`, `entry(name, agent)`; runtime-thread objects held as `Rc`), `resolve_tool_list` (resolveToolList, ambiguity text), `ToolStep` (agent, declared entries, `declares(entry)` by identity, `definitions()`, `pinned::<T>(key, init) -> Rc<T>` per-step data in a thread_local dropped with the step = the PTC registry's stepBindings), `assemble_for_step` / `assembling_step` (scoped thread_local; `AssembleContext::tool_step()` in system_prompt.rs reads it).
- tools.rs:
  - ToolHandler defaulted methods (no literal changes): `output_schema()`, `is_concurrency_safe(args)`, `project_content(exec, outcome)`, `execute_in(call, ToolScope{exec, tool_step})` (defaults to `execute`). Nested handlers read parent/root from `ToolScope.exec`; `ToolInvocation::root_call_id()` stays the call's own id (the workflow tool must switch to `execute_in` in 10b to report a nested root).
  - `Tools::set_root(ctx, Rc<dyn ToolRoot>)` per receiver scope (unscoped = every scope without its own), "Only one root tool registry may be installed in each scope", probe of the root's entries, unload keeps the selection unavailable (`TOOL_REGISTRY_UNAVAILABLE`) until replaced. Selections in a thread_local keyed by the Tools instance (`Drop` cleans it). `registrations(agent)` (what a root includes, registration order), `entries_for` / `entry_for` (getAll/get), `capture_step(agent)`; `definitions()` / `definitions_for()` / `present_call` answer from the selected root.
  - `execute_step(agent, turn, step, calls, signal, tool_step)` (execute = None step): holds the root it started with (`HeldRoot`, thread_local) — settles through it even if it unloads; Err(TOOL_REGISTRY_UNAVAILABLE) when unavailable; a call runs only the step's exact entry (else UNKNOWN_TOOL after policy); a registered tool a non-native root does not offer is refused before policy with "unknown tool \"x\"; tools you can call directly: …"; a panicking root lookup fails only that call.
  - The former `run` is now `prepare(ToolCall, entry, refusal)` / `dispatch(prepared)` / `complete(prepared)` (ScheduledToolPreparation stages; ToolCall carries parent / root_call_id / tool_step for nested calls, which append no tool/call or tool/result). complete: projectContent → post-execute (a failing projector skips post-execute) → finalizeContent → tools/result (now also for nested calls). `execution_mode(entry, args)` (fail-closed), `tool_not_found`.
  - `tools/ptc-dispatch-log` (`ToolsPtcDispatchLog`, `PtcDispatchLog`), `Tools::shape_dispatch_log` (failing listener → settled content + warning), `ptc_dispatch_start_data` / `ptc_dispatch_data` (types.ts key order).
- agent_loop.rs: `prepare` captures the step before the system prompt assembly and assembles inside `assemble_for_step`; `run_step` lists the step's declarations (sorted by name as before) and runs `execute_step` with it (`Agent.tool_step`).
- Tests (agent_loop tests::lifecycle, registry-composition.spec.ts cases): `a_selected_root_answers_steps_and_refuses_program_bindings`, `a_step_runs_only_the_entries_it_declared` (incl. a root unloading mid-batch), `nested_calls_run_the_staged_pipeline_without_session_events`, `ptc_dispatch_log_shapes_the_logged_copy_and_contains_failures`, `prompt_sections_read_the_step_their_assembly_serves`, `projected_content_reaches_post_execute_and_root_failures_stay_per_call`. Mutants 16/16 caught (m10a.json 13, m10a2.json 2, m10a3.json 1).
- Review: round 1 two SHOULD-FIX (projectContent stage before post-execute; panicking root lookup) fixed; round 2 one SHOULD-FIX (a failing projector must skip post-execute) fixed after the round with test + mutant; not re-reviewed.
- Thread policy: a first version put `Send + Sync` on ToolRoot / step pins (send_sync 38 → 41); moved to runtime-thread state, back to 213 (send_sync 38; baseline 216).
- Known differences: scopes are agent receivers (no preset scope chain, no tools.restrict/guard); the native batch stays sequential (execution_mode is for the PTC scheduler); no tools/change event (revision watch); no callingRoot probe; a root lookup error fails the call with its own text (no INVALID_TOOL_COMPOSITION mapping); without any selection the registrations are the entries (no tool-registry-native plugin needed); a panicking projector / root lookup fails with a fixed text.
- Review round 3: no BLOCKER.

### Checks
- Base (shared at start): lib suite 2367 passed / 11 failed (the known 11; tmpD/base.results). After C0 + B10a (final code): 2373 passed / the same 11 failed — only the six new tests differ; the session_host timing flake did not show. (C0's change is inside the existing desktop root test.)
- runtime `check --lib --tests` exit 0, desktop check exit 0, `build --bin dsh` exit 0; `node tools/thread-policy.mjs` 213 (send_sync 38; baseline 216): no rise.
- SDK replay: spine-B10a (round-1 fixes) 5/48, all 48 statuses identical to spine-B11; spine-B10af (final) 5/48, identical to spine-B10a. The PTC snapshots still fail: run_code needs 10b. No dsh processes left over. Shared tree untouched.

### Not done
- 10b (plugins/ptc/registry on these APIs: ptc.ts with the per-run scheduler over prepare/dispatch/complete + execution_mode, ptc-calls.ts, program-images, the 3,500-line spec, run_code mount; the workflow tool should override `execute_in` to report a nested root_call_id) — not started.
- 9 (subprocess control 'pipe' + streaming through a separate piped-spawn spec) — not started.
- Integrator: shared files touched by B10a are plugin_host/registries/{mod.rs, system_prompt.rs, tools.rs} + new tool_step.rs and plugins/agent_loop.rs (all in the patch).

## 2026-12-14 (new Mac) — round C items 10b (PTC registry on the B10a APIs) and 9 (piped subprocess spawn)

Work copy `rust-spine/work` re-copied from shared (C0 + B10a landed). Snapshots: `rust-spine/base-E/` (shared at start, = after-B10a), `after-B10b/`, `after-B9/`. Logs/scripts: `rust-spine/tmpE/` (full.sh/checks.sh/replay.sh/mkpatch.sh as tmpD; `*.results`, `lib-*.log`, `replay-*.log`, `mut/` = mutate.py + m10b*.json / m9*.json with logs, `expected/record-run-code.mts` + `run-code.json` = the original's run_code schema per runtime shape, recorded with the original's tsx, `ptc-turn.log` / `ptc-cancel.log` / `dptc.log` = single-scenario replays). Binaries `~/dsh-build/rust-spine-bins/dsh-B10b`, `dsh-B10bf`, `dsh-B9i`. Patch chain: `spine-B10b.patch` → `spine-B9.patch`; each `git apply --check -p1` clean on shared (+B10b for B9); shared + both = `after-B9` (plain copy in tmpE/applytest).

### 10b — `spine-B10b.patch` (9 files)
- New `plugins/ptc/registry/program.rs`: PtcToolRegistry (index.ts) + the run_code transport and per-run scheduler (ptc.ts); `calls.rs` (ptc-calls.ts); `images.rs` (program-images.ts); `tests.rs` (15 cases from ptc.spec.ts against a fake runtime); `fixtures/run-code.json` (recorded). `registry/mod.rs`: the plugin now mounts the root (set_root + sections tools:ptc-only/tools:sdk); still disabled in the base bundle (no composition data changed).
- Scheduler: one driver lane per run (tokio task spawned on demand, Notify wakeups, exits at quiescence under the lanes lock); starts in submission order with execution_mode re-read at start; parallel up to maxParallelSubCalls; exclusive alone, barrier held through commit; commits in submission order; settle events as tracked side work with backpressure; abandon after the run aborts; drain on settlement. Sub-calls go through Tools::prepare/dispatch/complete with parent = run_code call id, root = exec.root_call_id, the step.
- tools.rs: `PreparedCall::staged()`. workflow/tool.rs and shell/tool_bash.rs: handlers override `execute_in` and report `scope.exec.root_call_id` as the job's rootCallId (bash's old `root_call_id(call)` seam removed) — the bash change was the only remaining ptc-turn session difference.
- Mutants: 16/16 (m10b.json) + reset-release (m10b2) + bash nested root (m10b3) caught. Review: round 1 SHOULD-FIX (reset started release before aborting/admission) fixed with test; round 2 and round 3 (bash) no BLOCKER.
- Known differences: Rust calls always have an Agent (agentless paths not ported); ambiguous bindings fail run_code with ToolCompositionError/INVALID_TOOL_COMPOSITION; without any runtime the entry projects the default flavor instead of throwing; a binding result without a value gives the program null; arguments are already lossless JSON from the runtime (no snapshot step); StateOwner per Session id is process-wide; abort propagation from PtcCalls to the run signal is asynchronous (AbortSignal::any tasks); sandbox-mode-change abort of running calls is ported but not covered by a test; arguments of sub-calls are not schema-validated by the pipeline (as B10a).

### 9 — `spine-B9.patch` (5 files)
- New `plugins/shell/piped_spawn.rs`: PipedSpawnSpec (separate from SpawnSpec, so its 18 literals are unchanged) / PipedHandle / validate_piped / piped_env (controlEnvironment: reserved DSH_SUBPROCESS_CONTROL refused, marker added with control) / spawn_piped_local (setsid group, fd 7 control socket, stdin ignore|data, TERM→KILL ladder on terminate() or abort, adoption failure kills and fails, a cancelled spawn kills its unclaimed child). `SubprocessRuntime::spawn_piped` (default refusal; LocalSubprocess delegates).
- `plugins/ptc/node/process.rs`: the PTC launcher now uses spawn_piped_local (env = tombstones for every ambient name but the startup names); its own launch code removed; the 12 real-Node process tests pass unchanged.
- `plugins/subprocess_terminal.rs` (test only): `the_shell_inherits_no_descriptor_above_stderr` forced fd 200 with dup2 in the test process; with the new piped tests running in parallel the lib binary aborted twice ("IO Safety violation: owned file descriptor already closed"). Now fcntl(F_DUPFD, 200).
- Mutants 9/9 caught (m9, m9b, m9c). Review: round 1 two SHOULD-FIX fixed, NIT kept (two env reads); round 2 SHOULD-FIX (cancelled spawn) fixed; round 3 see reviews/spine-B9.out.
- Known differences: piped children are not in the provider's live set (no provider-disposal / host-exit kill; the PTC worker terminates its own); stdin 'pipe', 'inherit', waitForExit not ported; Unix only.

## 2026-12-14 (new Mac) — round C items 10b and 9 re-verified from a fresh work copy; PTC snapshot reasons

The previous worker stopped during the B9 replay (the section above has no checks/SDK part). This worker re-copied `rust-spine/work` fresh from shared (runtime, desktop, tools without target; `inventory/thread-policy-baseline.json`; old replay reports moved to `rust-spine/tmpF/prev-replay/`, `spine-B10af` = shared baseline copied back), checked that shared = `base-E`, and re-applied the two existing patches unchanged: shared + `spine-B10b.patch` = `after-B10b`, + `spine-B9.patch` = `after-B9` byte for byte (`tmpF/applytest/t`); `git apply --check -p1` clean on shared for B10b and on shared+B10b for B9 (`tmpF/applytest/t2`, plain copy, no repo). No source change was needed, so the patches in `integrator/` are the deliverables as they stand. Logs/scripts: `rust-spine/tmpF/` (full.sh/checks.sh/replay.sh as tmpE, `one.sh <bin> <scenario>` = one SDK scenario with vitest's default reporter → `one-<scenario>.log`, `fails.js`, `mut/`). Binaries `~/dsh-build/rust-spine-bins/dsh-B10b`, `dsh-B9`.

### Checks (fresh)
- Lib suite (agentflow `external_change_is_never_stranded_on_release` skipped as before): base 2373 passed / 11 failed; after B10b 2390 / the same 11 (only the 18 new registry/bash tests + 3 renamed `pure_tests`); after B9 2394 / the same 11 (+4 piped_spawn tests). The session_host flake did not show.
- runtime `check --lib --tests` exit 0, desktop check exit 0, `build --bin dsh` exit 0 after each patch. `node tools/thread-policy.mjs` 213 after each (baseline 216): no rise.
- Mutants re-run on the fresh copy: B10b 18/18 caught (m10b 16, m10b2 1, m10b3 1); B9 9/9 caught (m9 5 — its `ambient-env` text no longer exists and is superseded by m9b's — + m9b 2 + m9c 1, run as m9 (first 2) + m9b + m9c + m9d (last 3 of m9)). Restores checked with `diff -r` against `after-B10b` / `after-B9`.
- SDK replay (full, 48): spine-B10b 5/48, 0 status changes vs spine-B10af; spine-B9 5/48, 0 changes vs spine-B10b.

### PTC SDK snapshots (all still failing; reasons from single-scenario runs)
- ptc-turn: the sessions comparison now passes (the bash nested-root fix); it fails at the system-prompt header: (1) `ToolOutputMap` renders `unknown` for every ported tool — no ported handler implements `ToolHandler::output_schema()` (apply_patch, bash, create_goal, edit, get_goal, glob, grep, job_kill, job_list, job_output, list_agents, read, send_message, skill, subagent, subagent_fork, todo_write, update_goal, wait_agent, web_fetch, web_search, workflow, write; the original's schemas are in the recorded system prompt of snapshots/sdk/ptc-turn); (2) `template_echo` is missing: the fixture `packages/core/tools/tests/fixtures/literal-sdk.ts` registers a tool through `ctx.tools.register`, and sdk_cli/js_host.rs has no tools bridge for JavaScript plugins.
- ptc-turn-scoped: sessions pass; header fails on the run_code description (function-body flavour instead of the REPL flavour): the scenario patch *inserts* a second `ptc-runtime` row (persistent-in-memory) after the composition's per-call row. The original loader keeps one entry per id (vendor/loader/src/config/group.ts `create`: `tree.store[id] ??=`, then `update(options, true)` replaces its options), so the later row wins; the port's `plugin_host/loader.rs mount_tree` mounts both rows and the second fails "service \"ptcRuntime\" is already provided in this scope" (reproduced with `dsh --profile sdk --patch` and a one-row insert). Plus the two ptc-turn reasons.
- ptc-cancel, ptc-cancel-scoped: the fixture `cancel.mjs` listens on `tools/result` (nested exec with `parent` and `agent.cancel`); js_host refuses it at apply ("listener for \"tools/result\" is not bridged to JavaScript plugins yet"), so the run is never cancelled (single run: 120 s timeout; full run: STACK_TRACE_ERROR).
- desktop-ptc-context, desktop-ptc-context-scoped: their diffs are exactly desktop-context's (index shifts aside): snapshot clock fixture (`clock.mjs`) not applied (real time), `context:file-reference` and `tool:schedule` sections missing. No PTC-specific difference remains in these sessions.
- cua-run-code: computer-use is not ported (`unknown tool "cua_run_code"`, no `computer-use:dsh-cua` section).

### Not done / questions
- The loader duplicate-id rule (later row replaces the entry) is a plugin_host change outside 10b; not made. The JS tools bridge, the `tools/result` bridge, and per-tool output schemas are not made either (other areas' tools / sdk_cli).

## 2026-12-14 (new Mac) — round D: D1 (loader duplicate ids), D2 (output schemas of 23 ported tools), D3 (PTC cancel flake)

Work copy `rust-spine/work` re-copied from shared twice (after toolchain-1.100 + desktop-core; again after jsbridge2 + sdk-context); `work/desktop-core` added. Snapshots: `base-G/` (shared at start), `after-D1..D3/` (on base-G), `base-H/` (shared after jsbridge2/sdk-context), `afterH-D1..D3/` (final, = shared + the three patches = work). Logs/scripts: `rust-spine/tmpG/` (full.sh now also prints thread policy; mkpatch.sh also takes *.json and desktop-core; `mut/` mutate.py + mutate-bin.py (rebuild dsh + replay ptc-turn alone) with md1/md2/md2bin/md3*/ specs and logs; `record/` = the recorders for D2 and the original-cancel probe for D3). Binaries `~/dsh-build/rust-spine-bins/dsh-{base,D1,D2,H0,FINAL}`. Patch chain `integrator/spine-D1.patch` → `spine-D2.patch` → `spine-D3.patch`, each `git apply --check -p1` clean on current shared (+ previous); shared + all three = `afterH-D3` byte for byte (plain copy, no repo). The three touch none of the files jsbridge2/sdk-context changed.

### D1 — `spine-D1.patch` (plugin_host/loader.rs)
- `unique_rows`: per group list one row per string id; a later row replaces the earlier at the earlier position (group.ts `update` Object.fromEntries + `create` `store[id] ??=` / `update(options, true, true)`). Used by mount_tree, LiveLoader::reconcile, record_disabled.
- Test `a_repeated_id_mounts_once_with_the_later_rows_options` (mount, unchanged recompose keeps fibers, changed winner replaces the fiber — review SHOULD-FIX, added —, later/earlier disabled row, inside a group). Mutants 4/4.
- Known differences: an id repeated in two different groups still mounts twice (the original's tree-wide store moves the entry, order depends on async group activation); integer-like ids are not moved first (Reflect.ownKeys order).
- Review: no BLOCKER; SHOULD-FIX fixed (not re-reviewed).

### D2 — `spine-D2.patch` (18 files)
- `plugin_host/registries/tool_outputs.rs` + `fixtures/tool-output-schemas.json` recorded from the original (`dsh --profile sdk`, snapshots/sdk/bash-tool/cordis.yml + a JS plugin dumping `ctx.tools.getAll()` output.schema; `tmpG/record/record.mts`, `dump.mjs`, `dump.yml`); `fixtures/tool-output-ts.json` = the ToolOutputMap members of the recorded desktop-ptc-context prompt. Tests: coverage of the 23 names; each schema renders the recorded member.
- One `output_schema()` per handler: fs read / write+edit (by kind) / apply_patch / glob / grep, bash, job_output/list/kill (by kind), send_message / list_agents / wait_agent, subagent (+fork), web_fetch, web_search, workflow, both skill handlers; goal and todo via new `agentflow::OutputFnTool(closure, name)` (FnTool unchanged).
- Mutants: 2 fixture (cargo) + 5 handler (rebuild + ptc-turn replay) caught. No cargo test mounts these plugins together (the desktop root registers none without a session; tried and dropped).
- Review: no BLOCKER; SHOULD-FIX (cargo-level handler wiring test) kept: covered by the ptc-turn snapshot.

### D3 — `spine-D3.patch` (ptc/node/worker.rs, ptc/node/tests.rs, shell/signal.rs)
- Finding: a real divergence, not a test issue. The test's binding aborts the run signal before resolving. Original (probe `tmpG/record/orig-cancel.spec.ts` on the original runtime, 5 runs/mode): per-call "stop now", retained "execution canceled; retained variables were preserved", always — its abort listener settles the evaluation synchronously and the binding answers "ended". The port observed the abort asynchronously, so it mostly replied the value and got "...cleared" (what the test asserted); "...preserved" was the 1-in-14 flake.
- Fix: `Evaluation::ended()` (settled || signal aborted) at every child-facing settlement check; `AbortSignal::any` now aborts synchronously inside the source's abort (Shared state with weak dependents, fused state holds its sources strongly, first reason wins, no forwarding task). Test expects the original (3 runs/mode) and adds the spec's hot-loop case ("cleared"/"stop"); `any_aborts_with_its_first_source_synchronously`.
- Mutants: 6 caught (2 worker, 4 signal; three of the signal ones make tests hang — killed after >2 min, counted caught). 50 reruns of `plugins::ptc` under load: 0 failures (before: 1/25).
- Review: r1 BLOCKER (reason order) fixed, r2 BLOCKER (dropped intermediate fusion) fixed, r3 no BLOCKER; SHOULD-FIX (cross-thread registration race test) kept.
- Remaining: ptc-cancel-scoped now gives "...cleared" where the original gives "...preserved" (before: "tool call aborted"): agent.cancel still reaches the run through async hops — the tool call's RegistrySignal (bool watch) → `AbortSignal::from_registry` (task) → `Run` follower task (registry/program.rs). Needs the invocation signal to be an AbortSignal (or synchronous bridging); not done here.

### Checks
- Lib suite: base-G 2395/11; D1 2397/10 (spill flake passed), D2 2398/11 (same known 11); base-H 2405/11; final (all three on base-H) 2410/10 — only the new tests differ, spill flake passed. runtime `check --lib --tests` 0, desktop check 0, build 0 each; thread policy 210 (baseline 216) each.
- SDK replay (48): base 5 (0 changes vs B9), D1 5 (0), D2 5 (0; ptc-turn then failed only on template_echo), H0 5 (0), FINAL 8: ptc-turn, ptc-turn-scoped, ptc-cancel now pass; ptc-cancel-scoped see above.

## 2026-12-15 (new Mac) — round E: spine-E items 1–5 (briefs/round-e.md)

Work copy `rust-spine/work` re-synced from shared cycle 15 (139194f9; runtime/src, tools, desktop, desktop-core; `work/inventory` = shared inventory without replay; `work/upstream` symlink to shared for the node tests). Snapshot of shared at start: `rust-spine/base-I/`. Logs/scripts: `rust-spine/tmpI/` (full.sh with both skips, replay.sh, mkpatch.sh; `mut/` mutate.py + specs*.json + logs; `prev-replay/` = older reports moved out of work/inventory/replay). Binaries `~/dsh-build/rust-spine-bins/dsh-{base,E1,E2,E3}` (E3 = final). Deliverable `integrator/spine-E.patch` (15 files), `git apply --check -p1` clean on shared cycle 15 and on the cycle-16 working tree (winbugs touches none of the 15 files).

### 1 — synchronous AbortSignal for tool invocations
- agent_loop.rs: per-activity `caller_abort: AbortController` and a per-activity tool-call watch channel (`activity`, replaced by `rearm`; earlier channels kept in `retired` while a receiver holds them, so stale receivers stay open and never fire again). `fire_caller` aborts the controller, then sends `true` on the activity channel and `caller`. The model step's tool batch gets `tool_signal()` instead of `caller.subscribe()`.
- `AgentHandle::activity_signal(&Signal)` (new default method, None) — the agent answers only for its current activity channel (same_channel).
- `ToolInvocation::abort_signal(reason)` = any(follow(activity signal, reason), from_registry). `AbortSignal::follow` (signal.rs) aborts synchronously with its own reason.
- ptc/registry/program.rs: run_code uses `call.abort_signal(OUTER_ABORT)`; `Run::new` fuses with `AbortSignal::any` (no follower task).
- Result: ptc-cancel-scoped passes ("...preserved").
- Behaviour change: a tool call's boolean signal from an earlier activity no longer fires on a later activity's cancel (the original's per-turn controller); `caller` itself unchanged.
### 2 — no orphaned PTC node children
- piped_spawn.rs: the reaper waits with `waitid(WNOWAIT)`, then sets a `reaped` flag under a mutex and reaps; `GroupKiller::kill_unreaped` SIGKILLs the group only while unreaped. ptc/node/process.rs `GroupGuard` (held in worker.rs `Child`) kills on drop. Test `a_failing_or_timed_out_test_leaves_no_node_child` (panic case + timeout case, own runtime, shutdown_timeout 5 s, kill(pid,0) must fail). With the guard removed the test fails (and kills the orphan itself); before this, a panicking test's runtime drop would also wait forever on the child's blocking wait.
### 3 — schedule delivery writer resolution on the host
- destination.rs: `binding()` (live agents, bound writers, writers.open/create — includes the `LiveSqliteSessions::create` at live.rs:108 that Windows CI reported) runs on the host task with `debug_assert_host_thread!`; archive check, stored header and title run in `offthread::blocking` (`off_host`, a panic becomes RunError::Storage "task panicked with message …"). `outstanding()` split the same way. All 11 schedule_activity tests pass with `--include-ignored` on macOS (the destination test is still `ignore`d off Windows — consider un-ignoring). Thread policy 210 → 208.
### 4 — storageDomain
- New plugins/storage: dsh-storage (`storage` hub: backend registry, form mount), dsh-storage-json (`json` backend, `storage.backend.json`), dsh-storage-domain (`storageDomain` DomainFacility in a child that injects every routed backend service, as the original). open(name): already-open / backend-not-found / JSON root mkdir 0700, returns the DomainStorage medium; handle releases the name on close/drop. dsh-schedule injects storageDomain and opens `schedule` through it.
- Known differences: no storage-sqlite package (a route to sqlite leaves the facility pending, as an unregistered backend does in the original; desktop schedule is shell-served so nothing waits); no backend-level unit table; units/schema validation stay with the consumer.
### 5 — agentPresets.composedPreset: not ported (size below), tool-schedule stays rosterless.
- packages/preset/agent-preset-registry ≈1.1k TS lines (index 426, mount 216, composition-inventory 205, types 96, display 50, session 46, definition 39) + agent-preset/persona. Needs loader-mounted per-preset subtrees (generation per scope, retire/users), `sessionProjections` (agentPreset projection; fold exists in projection_view_contract.rs), `settings`, `agents`, session adoption. Disabled in base (SDK) bundles; enabled in headless and web-app. Plan: a separate item on plugin_host (loader scopes) after the desktop roster decision.

### Checks (final, E3)
- Lib suite (both skips): base 2437/11 → 2446/11, same 11 known failures, +9 new tests. One E2 run had `shell::bash_local::read_output_is_consuming_marks_stderr_and_separates_sections` fail (stdout/stderr interleave timing; passed in E1 and E3).
- runtime check --lib --tests 0, desktop check 0, build 0, desktop-core test 16 passed / 5 ignored, `node --test tools/port.test.mjs` 615 tests / 571 pass / 0 fail, thread policy 208 (baseline 210).
- Mutants: 21 caught (m1–m13, m15, m15b, m16, m17, m5b, m5d; m5c was a broken mutant), 1 survived: m14 (panic in the offline-inbox read; no test reaches that branch).
- Replay (snapshots/sdk): base 8/48; E1 and E3 (final) 9/48, the only change ptc-cancel-scoped failed→passed. Reports in rust-spine/work/inventory/replay/spine-{base,E1,E3}.json (not in shared).
- Cycle 16 (winbugs in the shared working tree): none of the 15 files changed; `git apply --check -p1` clean. The Windows CI host-thread failure at live.rs:108 (create from spawn_blocking in destination.rs) is the item-3 path, now on the host.
- No PTC node children left after any run (ps/pgrep).
- GPT review: r1 2 BLOCKER (stale receiver; storage pending — the second withdrawn in r2 after citing storage-domain/src/index.ts), 2 SHOULD-FIX fixed; r2 BLOCKER (has_changed identity) fixed with per-activity channels, SHOULD-FIX fixed with the reaper lock; r3 no BLOCKER, SHOULD-FIX kept: the termination ladder's straggler kill after exit and the unclaimed-handle kill (piped_spawn.rs, from B9) still signal without the reaper lock.
