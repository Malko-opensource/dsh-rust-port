# Thread policy: fix list for the 40 B sites (2026-12-12)

Source rows: `integrator/thread-audit/sites.csv` (class B). Policy: `integrator/briefs/thread-policy.md`.
Mechanism (landed in the shared tree, `runtime/src`): `host_thread.rs` (enter, `debug_assert_host_thread!`, `Holder`, `ReentrantGate`), `mailbox.rs` (`Mailbox`, `MailboxLoop`, `HostCx`, `Reply`), `offthread.rs` (`blocking`, `thread`). Ratchet: `tools/thread-policy.mjs`, `inventory/thread-policy-baseline.json`.

Every fix below has one of three shapes:

- **post** — the foreign thread keeps its I/O loop but hands each result to the runtime thread: `mailbox.post(move |cx| { ... host calls ... })`. Fire-and-forget; order is arrival order.
- **request** — a foreign thread that needs an answer from host state: `mailbox.request(move |cx| ...)`; `.await` it from async code, `.wait()` it from a blocking/pool thread (never on the runtime thread).
- **split** — host steps stay on the runtime thread in the awaiting task; only the pure I/O/compute step goes through `offthread::blocking(move || ...)`, with plain data in and out (no `Arc<LiveAgents>`, writers, `Context` captured).

## 0. Prerequisite (spine, once): run the loop and hand out the mailbox

- `sdk_cli::run` (already calls `host_thread::enter()`): create `let (mailbox, lane) = mailbox::mailbox("host")`, `ctx.provide("hostMailbox", Arc::new(mailbox.clone()), None)`, and run `lane.run(HostCx::new(Some(ctx.clone())))` as a `spawn_local` task on a `LocalSet` that wraps the existing `block_on` body (the body becomes `local.block_on(&runtime, ...)`). At shutdown: `mailbox.shutdown()` before `Root::settle`, so late posts are refused loudly instead of racing teardown.
- Areas get the mailbox with `ctx.get::<Mailbox>("hostMailbox")` in their plugin's `apply` (runtime thread) and move a clone into the worker they start through `offthread::thread(name, mailbox, f)`.
- Desktop: see section 1.

## 1. Desktop shell (16 sites) — real rework

| site | now | fix |
|---|---|---|
| backend.rs:295 (host mount) | `LiveSqliteSessions`, `LiveAgents`, `HostStreams`, `LocalJobs`, workspace migration built on a Tauri pool thread | Start one `dsh-host` thread with `offthread::thread`-style setup but call `host_thread::enter()` on it (it is the host, not foreign): current_thread runtime + `LocalSet`, mount the host there, `HostCx` holds the host parts (`cx.insert(Arc<LiveAgents>)`, …), run `MailboxLoop`. Return the `Mailbox` to Tauri state. |
| backend.rs:207 (`HostUse::blocking`, 29 callers) | `tauri::async_runtime::spawn_blocking` closure touching the host | **request**: `HostUse::blocking(f)` becomes `host.mailbox.request(move \|cx\| f(&host_from(cx)))` — `.await` in async commands, `.wait()` in sync commands (they run on Tauri's pool, never on `dsh-host`). Blocking store reads inside `f` move to `offthread::blocking` on the host thread (split). |
| main.rs:233 (registry op), main.rs:298 (session page), main.rs:364 (session tail), main.rs:388 (turn_outline), main.rs:489 (feed.follow), main.rs:502 (feed.cancel), host_stream.rs:19 (open_account), host_stream.rs:28 (open), host_stream.rs:52 (close) | `HostUse::blocking` callers | follow backend.rs:207 (request). feed.follow's frame callback: the host side posts frames to the Tauri channel (Tauri channels are `Send`), no host handle leaves `dsh-host`. |
| first_workspace.rs:158 | `tauri::async_runtime::block_on(resolve(..))` nested on a pool thread | **request** with an async body: the job spawns `resolve` as a local task on `dsh-host` and answers through a oneshot; the pool thread `.wait()`s on the `Reply`. No `block_on`. |
| main.rs:858 (RunEvent::Exit), startup_recovery.rs:245, :266, :273 | `block_on(quit::stop)` on the UI thread | **request**: `mailbox.request(\|cx\| start teardown)` returning a oneshot of the teardown result; the UI thread `.wait()`s (it is not the host thread), then `mailbox.shutdown()` and join `dsh-host`. |

## 2. MCP (6 sites) — real rework

| site | now | fix |
|---|---|---|
| mcp/manager.rs:799 (`dsh-mcp-manager` worker) | op queue thread creates plugin fibers (`owner.plugin`), busy-waits on activation, dispatches `StatusChanged` | The op queue becomes a runtime-thread task: a `spawn_local` loop over a `tokio::mpsc` (or each op a `mailbox.post`). Fiber creation, activation wait (await, no busy-wait), `set_status` listener dispatch all run there. The worker thread goes away. |
| mcp/manager.rs:769 (thread::scope + throwaway runtime + block_on) | helper used by :429 and :610 | delete the helper; the runtime-thread op loop awaits directly. |
| mcp/manager.rs:610 (close_record) | `fiber.stop_and_settle` on the worker via the helper | awaited in the op loop on the runtime thread. |
| mcp/wire/runtime.rs:12 (`dsh-mcp` thread with own runtime) | hosts every connection task; tasks reach `Tools::register` | keep the thread for wire I/O only: start it with `offthread::thread("dsh-mcp", mailbox, \|mailbox\| { build current_thread runtime; ... })`; connection tasks never hold `Context`/`Tools`. |
| mcp/client/connection.rs:564 (refresh_tools), :750 (enqueue_sync) | `sync_tools` → `tools.register`/dispose on the dsh-mcp runtime | **post**: `mailbox.post(move \|cx\| status.sync_tools(cx, tool_list))` with the fetched tool list as plain data; registration happens on the runtime thread. |

## 3. fs (3 sites)

| site | now | fix |
|---|---|---|
| fs/tool_fs.rs:125 (`blocking()` helper; tool_fs.rs:287,388,549, str_replace.rs:444) | whole tool bodies on the blocking pool, incl. `fs/observed` emits, intent waterfalls, skill invalidation | **split**: tool body runs on the runtime thread; intent waterfalls before, `observed` emits after, and only the read/write/stat steps in `offthread::blocking(move \|\| io(path, bytes))`. |
| fs/tool_fs.rs:112 (`Handle::current().block_on(ensure_cwd)`) | working_directory service run from a pool thread | **split**: resolve the cwd (await `ensure`) on the runtime thread before the blocking step and pass the path in. |
| fs/watch.rs:141 (notify callback thread) | calls consumer `WatchCallback` directly (latent) | **post**: the notify callback does `mailbox.post(move \|_\| callback(path))`; `WatchCallback` may then drop `Send + Sync`, and the ThreadId `Gate` (watch.rs:48-89) goes away (or becomes a `Holder` check). |

## 4. credentials (2 sites)

| site | now | fix |
|---|---|---|
| credentials/local.rs:756 (`dsh-credentials-local` worker) | document ops + `RecordUpdated` fan-out + `ctx.warn` on the worker | worker via `offthread::thread`; it does file I/O and answers each op by oneshot; `RecordUpdated` and warnings are emitted by the awaiting runtime-thread side (or **post**ed). |
| credentials/local.rs:1171 (nested runtime + block_on of the consumer's `Mutate` future under the file lock) | consumer decision runs on the worker's nested runtime | the decision future runs on the runtime thread: the worker takes the cross-process lock, sends "locked + current record" by oneshot, waits on a second oneshot for the decision, writes, releases. No nested runtime. |

## 5. skill (1 site)

| site | now | fix |
|---|---|---|
| skill/watch.rs:397 (watcher worker) | `flush()` → `invalidate` → `SkillRegistry::invalidate_cache` + `skills/change` listeners | **post**: worker started with `offthread::thread`; `flush()` does `mailbox.post(move \|_\| shared.invalidate())`. The ThreadId gate at skill/watch.rs:511 becomes a `Holder` comparison or disappears. |

## 6. session_fork / schedule_activity (5 sites)

| site | now | fix |
|---|---|---|
| session_fork.rs:416 | `spawn_blocking` with store reads + `writers.fork(..)` (LiveSqliteSessions) | **split**: store reads in `offthread::blocking`; `writers.fork` on the runtime thread after it returns. |
| schedule_activity/management.rs:272 (create), :339 (update) | `targets.validate` reads `LiveAgents::delegation_depth` in the blocking job | **split**: read `delegation_depth` (and other live-agent facts) before the blocking step; pass the numbers in. |
| schedule_activity/destination.rs:295 (outstanding) | `LiveAgents::schedule_agent`, `LiveAgent::has_reminder`, `writers.bound(..).inbox()` in the blocking job | **split**: resolve the live agent and bound writer on the runtime thread; only the archived/history store reads in `offthread::blocking`. |
| schedule_activity/destination.rs:389 (binding) | `schedule_agent`/`delegation_depth`, `LiveSqliteSessions` bound/open/create in the blocking job | **split**: header reads in `offthread::blocking`; binding, open and create on the runtime thread. |

## 7. session_host (check crate, 3 sites)

| site | now | fix |
|---|---|---|
| session_host_src/events.rs:80 (remote_events) | `summary_for` reads live writer snapshot + `agents.list()` off-thread | **split**: snapshot live writer and agent facts on the runtime thread (plain values), store reads in `offthread::blocking`. |
| session_host_src/routes.rs:105 (call_blocking: list, page, events, projections, search) | same mix | same split, per route. |
| session_host_src/session_query/observe.rs:133 | `observe_with` over the live writer snapshot + projection registry | snapshot + projection state on the runtime thread; serialisation off-thread if heavy. |

## 8. plugin_host / spine (2 sites)

| site | now | fix |
|---|---|---|
| plugin_host/context.rs:151 (`Handle::try_current().spawn` of a disposer) | disposer spawned on the caller's runtime (possibly MCP's or a nested one) | `Root` keeps the host `Mailbox` (or a `LocalSet` spawner); disposers always start on the runtime thread (`spawn_local`); `Root::settle` waits only on runtime-thread tasks. |
| plugin_host/context.rs:163 (nested runtime + block_on when no runtime is current) | disposer driven to completion on any thread | remove the fallback: disposal is runtime-thread only; reaching it elsewhere is a bug (`debug_assert_host_thread!` in `spawn_cleanup`, see spine.patch). Off-thread callers **post** the dispose. |

## 9. experimental (2 sites, latent)

| site | now | fix |
|---|---|---|
| experimental/inspector/fiber_hook.rs:77 (publisher thread) | `FiberSource::fiber_records()` off-thread (test impl only) | runtime thread snapshots fiber records (a **post**ed job or a timer task) and sends plain records; publisher thread only serialises. |
| experimental/webhook/runtime.rs:218 (`std::thread::spawn` per invocation) | rule callback + `SessionStarter::create_session` off-thread | invocation is a runtime-thread task; HTTP/verify I/O via `offthread::blocking`; `create_session` stays on the runtime thread. |

## Order and checks
1. Spine section 0 (loop + `hostMailbox`) and section 8, with `spine.patch` applied (layer D assertions).
2. Mechanical posts: skill, fs/watch, credentials:756, session_fork, schedule_activity, session_host, experimental.
3. Real rework: desktop host thread, MCP op loop + wire, fs tool split, credentials mutate.
4. Each area: replace `std::thread`/`spawn_blocking` with `offthread::{thread, blocking}`; run `node tools/thread-policy.mjs --write-baseline` after the counts drop (the ratchet only goes down); reviews check the area against the policy brief.
