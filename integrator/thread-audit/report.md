# Thread-use audit (2026-12-12)

Source: read-only audit of /Volumes/Backup/dsh-rust-port/runtime/src, desktop/src and check-crate-only code (core-permissions windows_acl/sandbox_local/user_questions, core-session-host). Per-site rows: sites.csv (file,line,kind,area,touches,class,fix). Policy: ../briefs/thread-policy.md.

Classes: A = isolated (I/O/compute, result handed back by channel/join); B = host-state VIOLATION (agent/session/plugin-host state or listeners touched off the runtime thread); C = module-private shared state (ordering-sensitive, contained). Test-only spawns not counted; the main runtime at sdk_cli.rs:139 not counted.

## Counts
192 sites: 40 B, 56 C, 96 A.

| area | B | C | A |
|---|---|---|---|
| plugin_host | 2 | 0 | 0 |
| plugins/mcp | 6 | 0 | 6 |
| plugins/fs | 3 | 0 | 4 |
| plugins/credentials | 2 | 0 | 1 |
| plugins/skill | 1 | 0 | 2 |
| plugins/shell | 0 | 4 | 2 |
| plugins/context | 0 | 1 | 0 |
| plugins/spill | 0 | 0 | 2 |
| plugins/interim | 0 | 0 | 1 |
| session_fork | 1 | 0 | 1 |
| schedule_activity | 4 | 0 | 11 |
| sqlite_sessions | 0 | 3 | 3 |
| sdk_cli | 0 | 1 | 1 |
| office_* | 0 | 1 | 2 |
| operation_history | 0 | 1 | 0 |
| workspace_files / local_watch | 0 | 1 | 3 |
| attachment_store / read_tool / profile_default_model | 0 | 0 | 6 |
| experimental/inspector | 1 | 5 | 0 |
| experimental/webhook | 1 | 0 | 0 |
| experimental/cua + cua_windows | 0 | 12 | 2 |
| experimental/environment | 0 | 6 | 3 |
| experimental/hook_protocol | 0 | 1 | 0 |
| desktop | 16 | 20 | 39 |
| check: session_host | 3 | 0 | 1 |
| check: sqlite_sessions + permissions | 0 | 0 | 6 |

mcp, fs, credentials, skill, shell, context, spill are not yet declared in plugins/mod.rs (only agent_loop, captured, core, interim, llm_replay, session_persistence_jsonl are).

## Top B sites
1. desktop/src/backend.rs:207 + :295 — no host runtime thread on desktop. Host (LiveSqliteSessions, LiveAgents, HostStreams, LocalJobs) mounted on a Tauri pool thread; HostUse::blocking (29 callers, 16 B) touches it from pool threads: main.rs:298/364/388/489/502, host_stream.rs:19/28/52, first_workspace.rs:158; teardown block_on on the UI thread: main.rs:858, startup_recovery.rs:245/266/273. Tauri's runtime is multi-threaded; desktop/src has no current_thread runtime or LocalSet.
2. plugins/mcp/manager.rs:799 — manager worker creates plugin fibers via owner.plugin (client/mod.rs:250-255, busy-waits on another thread's activation) and dispatches StatusChanged listeners (manager.rs:652).
3. plugins/mcp/wire/runtime.rs:12 (own runtime thread) and client/connection.rs:564/750 — enqueue_sync → sync_tools → tools.register on the host Tools registry (client/status.rs:183).
4. plugins/mcp/manager.rs:769/:610 — new runtime per call; host.dispose → fiber.stop_and_settle off-thread.
5. plugins/fs/tool_fs.rs:125 — fs tool bodies on spawn_blocking dispatch fs/observed listeners (service.rs:770-779 → skill invalidation → skills/change) and edit/delete-intent waterfalls (service.rs:760,765).
6. plugins/fs/tool_fs.rs:112 — Handle::current().block_on(ensure_cwd) on a pool thread runs the working_directory service.
7. plugins/credentials/local.rs:756 + :1171 — worker fans out RecordUpdated listeners (credentials/mod.rs:281-286); consumer's Mutate future runs on a nested runtime under the file lock.
8. plugin_host/context.rs:163 + :151 — disposer runs on a nested runtime when none is current, or on the caller's runtime (possibly MCP's or a nested one).
9. plugins/skill/watch.rs:397 — watcher worker runs invalidate → SkillRegistry::invalidate_cache → skills/change listeners (registry.rs:290-296).
10. session_fork.rs:416 (writers.fork :478); schedule_activity/destination.rs:389, :295 (LiveAgents schedule_agent / delegation_depth, LiveAgent::has_reminder, LiveSqliteSessions bound/open/create :136-185); management.rs:272/339 (delegation_depth :123).
Remaining B: check-crate session_host_src/events.rs:80, routes.rs:105, session_query/observe.rs:133 (live writers, agents.list() off-thread); plugins/fs/watch.rs:141 (notify thread calls consumer WatchCallback; latent); experimental/inspector/fiber_hook.rs:77, experimental/webhook/runtime.rs:218 (latent, test impls only).

## API surfaces that force cross-thread use
- Listener bound: plugin_host/events.rs:17-19 requires Event::Listener: Send + Sync; listeners/listeners_for (:42,48) hand out Arcs any thread can call. Same in registries/agents.rs:35-173, commands.rs:58, llm.rs:56, system_prompt.rs:15-18, events.rs:71.
- Callbacks invoked from library/worker threads: fs/service.rs:557 (WatchCallback), local_watch/native.rs:23, local_watch/mod.rs:23, skill/watch.rs:324-325, cua/held_inputs.rs:473-474, inspector/fiber_hook.rs:16, webhook/runtime.rs:54, environment/daemon.rs:180, cua/native_wire.rs:469, shell/subprocess.rs:133,996.
- Thread-identity checks (on a current_thread runtime every task shares one ThreadId, so these misjudge reentrancy; Condvar waits park the only runtime thread): agent_loop.rs:295,328-330,442 (publishing_on_current_thread; used by shell/tool_jobs.rs:410, agentflow/interim_host.rs:136,161), agentflow/dispatcher.rs:22-36,88,119, permissions/permission_presets.rs:150-158, fs/watch.rs:48-89, skill/watch.rs:511, cua/native_wire.rs:503,747,1180.
- Blocking waits reachable from the runtime thread: mcp/client/mod.rs:79-85, context/file_reference.rs:321, operation_history/journal.rs:115-120, sqlite_sessions/group.rs:77-80, check-crate sandbox_local/mod.rs:485-494.

## Other runtimes / block_on running host code off the main thread
mcp/wire/runtime.rs:12-20, mcp/manager.rs:769, credentials/local.rs:1171, plugin_host/context.rs:163, fs/tool_fs.rs:112; desktop first_workspace.rs:158, main.rs:858, startup_recovery.rs:245/266/273; Tauri's multi-thread runtime.

## Test-only spawns that encode cross-thread access (rewrite with the ThreadId semantics)
agent_loop.rs:2623 (inject while another inject delivers), shell/tool_jobs.rs:1093 (publish_concurrently), agentflow/tests.rs:1223 (thread loops agent.append), permissions/tests.rs:1287,1331 (presets.set to test SwitchGate).

## Rework vs mechanical
Real rework: desktop (one dedicated host thread with a current_thread runtime; route all host calls to it); plugins/mcp (manager op queue as a runtime-thread task; MCP runtime does wire I/O only; tool registration and fiber create/dispose back on the runtime thread); plugins/fs tools (split I/O steps from host steps: intent waterfalls, observed emits, cwd); credentials modify_record (decision future on the runtime thread; async lock or lock-holding worker + oneshot); plugin_host disposal (runtime-thread only, no nested-runtime fallback); ThreadId reentrancy semantics in agent_loop, agentflow, permission_presets and their tests (API decisions).
Mechanical post-to-runtime: skill/watch.rs:397, credentials/local.rs:756, fs/watch.rs:141, session_fork.rs:416, schedule_activity destination.rs:295,389 and management.rs:272,339, check-crate session_host (snapshot on the runtime thread), latent inspector/fiber_hook.rs:77 and webhook/runtime.rs:218.
Keep (C): sqlite_sessions writer/commit/derivation/compaction, shell pumps/reapers, cua/cua_windows/environment process plumbing, office_preview queue, operation journal, workspace_files changes, js_host reader, file_reference indexer.
