# Experimental worker B: what remains (handoff, updated 2026-12-12 after Codex b9)

Worker B stopped after Codex review b8. All b3 to b8 blockers are fixed, and so are the b6 glob, callback-order and idle-writer should-fixes; the should-fixes not fixed are under "Known remaining fidelity gaps" (see "State at handoff"). The packages below are not ported. The original is pinned at `/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/`. The brief is `/Volumes/Backup/dsh-rust-port-checks/experimental-brief.md`.

## Not ported

1. **browser-use** (4 packages). Do these first. A draft exists, but it is NOT in the shared tree.
   - Draft location: `/Volumes/Backup/dsh-rust-port-checks/expB-worker/runtime/src/experimental/browser_use_runtime/` (`mod.rs`, `mcp.rs`, `resources.rs`). It is registered only in the private check crate and has 13 passing tests there.
   - `resources.rs` is a synchronous `SessionResources<T>`. It covers acquire once, exclusive reservation, failed acquisition retry, FIFO queue, cancellation, close memoization, the `disposed` abort reason and BROWSER_CLEANUP_FAILED. It ports every case of `tests/resources.spec.ts` except "honors caller cancellation between shared readiness and the waiting continuation", which is microtask-ordering only.
   - `mcp.rs` covers the `BrowserMcpConfig` schemastery union and `validateBrowserMcpConfig`. It was checked against node recordings (`expB-worker/probes/bmc-out.txt`). It also builds the argument lists for chrome-devtools-mcp and playwright-mcp, and the `PLAYWRIGHT_MCP_*` env scrub.
   - To adopt it: copy the directory into `runtime/src/experimental/`, add `pub mod browser_use_runtime;` to `experimental/mod.rs`, then review it.
   - Still open in browser-use-runtime: `mountSessionMcp` (Session-scoped MCP client, tool masking, prompt readiness). It is host glue and needs the MCP client and the tool registry.
   - Still open: browser-use-stagehand-native (worker-rpc, worker-client, launch, native; about 700 src lines) and the locale JSON of the two MCP providers.
   - Host needs for `SessionResources`:
     - `is_live(agent)`, equivalent to `ctx.agents.get(id) === agent`;
     - a call to `owner_disposed(agent)` when the Agent's scope is disposed;
     - a `warn` logger;
     - an abort reason with code `disposed` for `{kind:'disposed'}`.
2. **cua-mcp**. Not started.
3. **computer-use-cua-driver-mcp** and **computer-use-cua-driver-native**. Not started.
4. **cua-macos**. Not started; it was planned to come last.
5. **native-schema JSON**. `cua/native_schema.rs` builds the field and enum admission tables, and `native_protocol_with(platform_fields, private_operations)` now looks up method and params by name. It still does not produce the complete `.json` wire schema that the pinned Windows generator reads (`cua-windows/native/generate-protocol.ts:6`).

## State at handoff (shared tree)

Modules: `cua`, `cua_windows`, `webworker_packer`, `webworker_runtime`, `frame_forwarding`, `bundles`.

Private check crate test counts after b9: 77 cua, 25 cua_windows, 7 webworker_packer, 7 webworker_runtime, 4 frame_forwarding, 2 bundles.

b5 changes. They were made and verified in the check crate and copied into the shared tree only after they passed:
- `held_inputs::HeldInputOwners::ready` makes its return, wait or replace decision from one observation of the owner's `closing` state. It holds the owner mutex, inside the registry lock, from that observation until the decision. A replacement is installed only after `Done` and the failure gate. A test-only hook races `close` against that observation (`a_close_racing_admission_never_overlaps_a_replacement`).
- `native_wire::NativeConnection::new` takes a new argument, `wait_for_close: WaitForClose` (`FnOnce() -> Result<(), NativeError>`), which is the channel's `waitForClose`. For Windows, pass `move || channel.wait_for_close()`.
  - The transport wait runs once, and later callers share its result.
  - `dispose` queues the active request's cancel frame before anything else. It then runs the cleanups, invalidates the connection, and awaits the transport wait, including any failure it returns.
  - A failed `request_cleanup` also awaits the transport wait (`rejectAfterCleanup`).
  - A fatal ordinary request, and a request refused because the connection is closed, start and join disposal (pin `native-client.ts:228`, `:142`).
  - Cleanup order (as changed in b6): see the b6 list below.
  - Failures are no longer deduplicated by value. Only copies of the connection's latched failure count once, because in the pin all callbacks rethrow that same object.
  - `combine_failures` now follows the pin's "an aggregate includes the other" rule. It checks this by text: the aggregate's message contains the other error.
  - Ported pinned tests: `native-client.spec.ts:354` (both variants) and `:368`, plus a disposal test with no callbacks that checks the cancel frame and the transport failure.
- `cua_windows`: the last in-flight pipe operation to return completes a pending release (`release_if_drained`), so the handle is never abandoned. An early-exit stderr wait that reaches the startup deadline returns NATIVE_CONNECT_TIMEOUT.
- `abort::AbortSignal::any` reads all inputs under one snapshot lock.

b6 changes:
- `native_wire` cleanup order. Superseded by b7: the b5 per-registration reservation was removed, and the 50 ms `CLEANUP_YIELD` timer was replaced in b7.
  - `dispose` starts callbacks one at a time, in registration order. It reads `can_request` when each one starts.
  - The next callback starts as soon as the previous one yields: it reaches `request_cleanup` (taking its place in the queue), it returns, or `CLEANUP_YIELD` (50 ms) passes.
  - `request_cleanup` admits waiting callers first come, first served. No place is reserved for a callback that has not requested yet.
  - New tests: `a_waiting_callback_lets_later_callbacks_request` (the b6 deadlock case) and `can_request_is_read_when_each_callback_starts`.
- `native_wire`: the writer queue sender is dropped once the transport wait settles, so the idle writer thread ends.
- `cua_windows::owned_pipe`: the interrupt calls `CancelIoEx` while holding the same lock that `release` takes the `File` under, and only while the file is still owned. The cached raw handle is no longer used for cancellation.
- `glob.rs`:
  - `+` and `?` after `@(…)` are quantifiers (`@(a|b)+`, `@(a|b)?x`). After the other extglobs they are refused.
  - An extglob directly after an extglob is refused.
  - The nesting scan skips character classes, so `@([@(])` matches `@` and `(`.
  - Cases are recorded in `probes/pm-group3.cjs`.

b7 changes (cooperative cleanup steps, no timer):
- `CleanupFn` is now `Fn(bool) -> CleanupStep`. This is an API change for host adapters.
  - `CleanupStep` has three forms. `Done(Result)` settles. `Then(next)` is the pin's `await` of a settled promise, `Promise.resolve().then`. `Await(PendingCleanup, next)` awaits a native request or another blocking settlement.
  - `CleanupStep::drive()` runs a chain inline.
- `NativeConnection::begin_cleanup(method, params) -> PendingCleanup` takes the request's place in the first-come queue at once, and writes the frame at once when the wire is free. `request_cleanup` is `begin_cleanup(..).wait()`.
- `dispose` drives every callback on one thread, in the pin's microtask order:
  - first steps run in registration order, and `can_request` is read as each one starts;
  - a `Then` step runs after every step queued before it;
  - an `Await` continuation is queued once its settlement arrives and the ready queue is empty.
- The internals moved into `Shared`, and `send` was split into `start` and `finish`.
- `HeldInputClient` changed:
  - `request_cleanup` was replaced by `begin_cleanup(self: Arc<Self>, method) -> PendingCleanup`;
  - `register_cleanup` takes `Box<CleanupFn>`.
  - The owner's registered callback is `close_step`: the synchronous abort and claim, then one `Then` turn (held-inputs.ts:60), then an `Await` on `releaseHeldInputs`.
- The pin's order was recorded with a vitest probe in the runnable copy. The probe file was deleted afterwards; its source and results are kept in `expB-worker/probes/b7-order.tail.ts` and `b7-order-results.txt`. Ported as `cleanup_requests_follow_the_pins_microtask_order`:
  - `[hop,now]` gives b a
  - `[now,hop]` gives a b
  - `[now,now]` gives a b
  - `[hop2,hop,now]` gives c b a
  - `[twice,now]` gives a b a2
  - `[hop,hop]` gives a b
- New test `a_held_input_close_lets_an_immediate_later_request_go_first` uses a real `HeldInputOwners` owner over a `NativeConnection`, plus an immediate later callback.
- The `:354` "additional" test is now honest (see also the b8 list below). It builds the pin's `AggregateError([original, local], "Resource cleanup failed")` and asserts the recorded difference: Rust wraps both errors, where the pin returns the aggregate itself.
- `webworker_packer/glob.rs`:
  - `(…)+` and `(…)?` after a bare group are regex quantifiers, as in picomatch.
  - An unescaped `(` inside a bare group or an extglob body is refused, so `@((a|b))` is refused too. An escaped `\(` is a literal in both.
  - An extglob directly after a group is refused.
  - Cases are recorded in `probes/pm-group2.cjs`.

b4 changes:
- `held_inputs`: `begin_close` publishes `closing` before `stop` returns; `ready` decides wait-versus-install under the registry lock; the registered cleanup returns the close `Result`; `register_cleanup` returns `Result`; `track` refuses an owner that began closing during registration.
- `native_wire`: `NativeConnection::register_cleanup` and `dispose` (cancel the active request, settle cleanups with `can_request`, collect failures with `combineFailures`, invalidate).
- `cua_windows`: `pipe_transport_releasing`; a forced shutdown closes the pipe handle after in-flight I/O returns; `WindowsHelper::stop` destroys every tracked channel with NATIVE_CLOSED; the early-exit stderr wait observes the startup signal.
- `abort`: aborts and reason scans share one snapshot lock, so a combined reason is latched.
- `application_access`: abort check before native dispatch; numeric revoked/revision recheck; the getApp test uses a string selector.
- `webworker_packer/glob.rs`: bare groups `(a|b)` match picomatch (`!(a|b).js` in `files` excludes `a.js`); unbalanced and nested groups are refused.

The last shared check ran on 2026-12-12 after the b9 copy: `cargo-q.sh check --offline --manifest-path runtime/Cargo.toml --lib --tests`. It exited 0. The shared worker B files are byte-identical to the private check crate. There, the cua suite passed 80 runs in a row (77 tests) and every other suite passed. The Windows extract was not touched in b7, b8 or b9.

Windows check: the pipe code was re-checked after b6 (unchanged in b7 and b8) with `cargo clippy --target x86_64-pc-windows-msvc` in `/Volumes/Backup/dsh-rust-port-checks/wincheck`; it is clean.

Windows code was checked only by compiling it. The overlapped pipe code compiled clean, clippy included, for `x86_64-pc-windows-msvc` in the temporary crate `/Volumes/Backup/dsh-rust-port-checks/wincheck`. The full crate cannot be checked for that target on the Mac because the C dependencies (sqlite, zstd, aws-lc) need MSVC. No Windows run was done.

b8 changes (promise model):
- `PendingCleanup` is a promise cell. It settles exactly once, whether or not anyone observes it; dropping it only discards the outcome.
  - `settlement()` returns a `(Settle, PendingCleanup)` pair, the equivalent of `Promise.withResolvers()`.
  - `from_wait` runs the wait on its own thread and settles the cell with the result.
- Each connection has a cleanup pump thread. It admits, awaits (under the request's deadlines) and settles every begun cleanup request in order, whoever waits on it. A dropped handle no longer strands the queue, and native settlements arrive in wire order.
- `dispose`'s driver has two queues:
  - A ready queue of microtasks: callback starts, `Then` steps, and `Await` continuations whose settlement happened on the driver thread or before the await.
  - An arrivals queue of macrotasks: settlements from other threads, queued in settlement order and taken only when the ready queue is empty.
  - `can_request` ignores failures that other threads latched after the current turn began. The new `State.failed_by` records which thread latched the failure.
- `held_inputs::settle_close`: a panicking `released` or `failed` hook becomes the close's failure, and `Closing::Done` is still published and waiters woken.
- New tests:
  - `a_settled_wait_keeps_its_place_ahead_of_a_later_turn` (resolve and caught reject; A, B as recorded against the pin by Codex b8);
  - `queued_requests_progress_whoever_waits` (X, A, B, with and without dropping A's handle);
  - `can_request_ignores_failures_delivered_during_the_turn`;
  - `a_panicking_hook_still_settles_the_close`.

b9 changes (no callouts under locks; event delivery between turns):
- Lock cycle (blocker 1). No lock is held while another is taken, and settlements and the transport closer never run under a lock:
  - `Shared::fail` no longer calls the closer. It moves the closer to `State.close_now`. The new connection guard `Locked` runs it once the lock is released, either on drop or before a condvar wait (the waiter treats that as a spurious wakeup).
  - The driver pops a task under its queue lock and releases that lock before it takes the connection lock to read the turn's failure snapshot.
  - `NativeConnection::drop` takes the closer, then calls it unlocked.
- Settlement origin (blocker 2). A settled cell records the thread that settled it (`CellState::Settled(outcome, ThreadId)`), and `on_settle` passes that thread. When an await registers on an already-settled cell, the continuation goes to `ready` only if the driver settled it. A settlement from the pump, the reader or a `from_wait` thread always goes to `arrivals`, even when it happened before registration.
- Pump handshake (blocker 3). The driver now lives in `Shared.driver` with `busy` and `done` flags. `Driver::wait_idle` returns once no task is running or queued. For each job, the pump:
  - takes and processes the outcome (deadlines; on failure, `fail` and `reject_after_cleanup`);
  - waits until the driver is idle (I/O events are delivered only between turns);
  - lets direct waiters on that ticket leave (ordinary requests go first, should-fix);
  - if the wire is free, writes the next queued cleanup (the pin's `.catch()` reaction runs ahead of the caller's continuation);
  - settles the cell;
  - waits until the driver is idle again (it has drained the continuation) before it takes the next outcome.
  While the pump holds an undelivered job (`State.pump_holding`), `begin_cleanup` queues instead of writing at once.
- can_request gap: `failed_by` is set by the first `Shared::fail` call, even when the wire latched the failure itself (an oversized cleanup frame). The next callback now sees `false`, as the pin does: `[true, false]`.
- New contract (dispose doc): a step must not block on a cleanup request (`PendingCleanup::wait`, `request_cleanup`). It returns `Await`. Blocking would deadlock now, because replies are delivered only between turns.
- New tests. All except the last run 200 iterations each:
  - `a_failure_closer_may_settle_an_awaited_gate` (deadlock; an oversized helper reply fails the reader. The first version shut the helper socket down, but on macOS a socketpair `shutdown(Both)` occasionally failed to wake the peer's blocked `recv` under parallel load. That was a test-transport artifact, so the test now uses data instead.);
  - `an_early_reply_waits_for_the_turn_to_drain` (X, B, A);
  - `a_settlement_made_elsewhere_stays_an_event_when_observed_late` (B, A);
  - `the_next_reply_waits_for_the_previous_settlements_continuation` (X, A written; A and B reject NATIVE_DISPOSED; B never written);
  - `a_waiting_request_goes_ahead_of_a_queued_cleanup` (X, request, A);
  - `a_refused_cleanup_frame_fails_the_next_callbacks_can_request` ([true, false]).
- Verification:
  - Each of the six new tests failed against the b8 code (the deadlock test hung until its 10 s guard).
  - On b9, the cua suite passed 80 full runs in a row.
  - Each stress test passed 10 standalone runs of 200 iterations.

## Host integration still owed (plain Rust APIs, no registry)

- `cua::application_access::execute_operation`. The host supplies:
  - `native(method, params, signal)`, which is `callNative` without the getApp tail, sending on this Agent's client with the execution `callId`;
  - `AccessClient` (disposed, invalidate, dispose);
  - `AccessQuestions::ask`;
  - for the persistent store, `ProfileLocks` and `PermissionStorage`;
  - the system-input route's `prepare`.
- `cua::held_inputs::HeldInputOwners`. The host supplies:
  - `HeldInputClient` (request, request_cleanup, register_cleanup) over `NativeConnection`;
  - an `on_failed` hook (logger plus `agent/error`);
  - an `on_released` hook (inbox notice);
  - the middleware hooks (`tools/execute`, `tools/result`, `agent/pre-step`) that call `ready`, `release`, `stop` and `reminder`.
- `cua_windows`: open with `connect_pipe` + `owned_pipe`, then pass the result to `WindowsChannel::open`.

## Known remaining fidelity gaps

- Extglobs: accepted as a recorded difference (Codex b4 found 0 uses in 482 pinned manifests). Refused forms: nested extglobs and groups, `!(…)` at the start or after a wildcard, more than one negation, unbalanced `(`.
- `withWindowsLog` (exception-log tail appended to helper errors) is not ported; stop uses plain NATIVE_CLOSED.
- The watchdog stops interrupting stuck pipe I/O after 30 s. The release still runs when that I/O finally returns.
- Error identity is approximated by value equality, and aggregate inclusion by message text, because `NativeError` has no identity or component list (`code` and `message` only; about 210 struct literals). Codex b6 still flags this. The pinned `AggregateError([original, local], "Resource cleanup failed")` case would need a component list on `NativeError`.
- A callback that blocks inside a step (rather than returning `Await`) holds up disposal's driver until it returns. If it blocks on a cleanup request, it now deadlocks, because the pump delivers replies only between driver turns (b9). The pin cannot block, so callbacks must express their waits as `Await`.
- `held_inputs` `close_step` for a close already claimed elsewhere awaits it through `from_wait`. That is always an event (b9), even when the close has already settled, whereas the pin's `await this.closing` would then be a microtask. The difference is one turn of ordering in that rare case.
- The macrotask order of settlements from different blocking sources (`from_wait` threads versus native replies) follows real completion time, as in the pin's event loop.
- Startup stderr drain thread (Codex b6/b7 should-fix, deferred): a descendant that keeps the inherited stderr open can leave the detached drain thread blocked in `read()` until that descendant exits. Interrupting it needs platform-specific code (`CancelSynchronousIo` on Windows, a poll loop on Unix).
- Registered cleanups must not call `request` or `dispose`; that would deadlock, as the pin's contract also forbids. If an earlier callback blocks on something other than the connection, a later callback's first request waits behind it.
- Zod `Number()` coercion of `{"toString": null}` throws in JS; Rust treats every object as NaN.
- Zod records with an enum key schema are exhaustive in zod 4 (missing keys give invalid_type). They are not modelled.
- The frame-forwarding viewport diagnostic reports the first field only.
