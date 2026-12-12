# Thread policy for the Rust port (draft, 2026-12-12)

## Why
The original runs on one Node event loop: agent, session and plugin-host state is touched by one thread, in a fixed order, and only blocking I/O goes to libuv's pool with results handed back to the loop. The port never wrote that down. Its main runtime is already a tokio current_thread runtime (runtime/src/sdk_cli.rs:139), but modules spawn OS threads and blocking tasks that reach host state directly, and shared state is wrapped in Arc<Mutex<..>>. Most review BLOCKERs today (shell, agentflow, mcp, spine, fs watch) were races, re-entrancy deadlocks and teardown-order bugs from exactly this. Nobody chose multi-threaded host state; it accumulated.

## The rule
1. Host state lives on the runtime thread only. Host state = agents and their handles, the agents registry, plugin_host Context / fibers / registries, event and listener dispatch (session/event, inbox, agent/*), session persistence and live writers, tool registries, and every plugin callback.
2. Other threads (OS callbacks, process pumps, file watchers, blocking I/O, CPU work) never touch host state. They send a message to the runtime thread, the way libuv hands results back to the loop.
3. Module-private state that only its own worker thread and the runtime thread share is allowed, but the runtime thread must apply the result in a task it owns (no host calls under that lock).

## The mechanism (layers, cheapest first)
A. **Lint (clippy disallowed-methods, ratchet).** runtime/clippy.toml bans std::thread::spawn, std::thread::Builder::spawn, tokio::task::spawn_blocking, tokio::runtime::Runtime::new and Builder::new_multi_thread outside one module, `runtime/src/offthread.rs`. That module offers the only sanctioned doors:
   - `offthread::blocking(f) -> impl Future<Output = T>`: f: FnOnce() -> T + Send, with no host types reachable (enforced by layer C);
   - `offthread::thread(name, f)` for long-lived OS-side loops; f receives a `Mailbox`, not host handles.
   A tool test (tools/thread-policy.test.mjs, run by port.test.mjs) counts existing violations into inventory/thread-policy-baseline.json and fails if the count rises (ratchet: it may only go down). Report mode first, enforce when the baseline reaches zero.
B. **Mailbox.** `runtime::mailbox::Mailbox` (Send + Clone): `post(job: impl FnOnce(&HostCx) + Send)` queues a job that a runtime-thread task runs in arrival order. This is the only way a foreign thread reaches host state. Watcher callbacks, pump threads and MCP's runtime thread post through it.
C. **Types (compile-time, spine).** Host handles become !Send (a PhantomData<*const ()> marker on Agent, AgentHandle, Context, registries); listener types drop `+ Send + Sync` and use Rc; tasks holding host state use spawn_local on a LocalSet. After this, any thread closure that captures host state fails to compile. This is the strong guarantee; it needs the spine and touches every area once, so it comes after A and B.
D. **Runtime assertion (transition aid).** `host_thread::enter()` records the runtime thread id at startup; `debug_assert_host_thread!()` at host entry points (Agent methods, Context, dispatch, persistence) panics in debug builds and tests when called from another thread. It catches violations in code that still compiles under the old Send types, until C lands.

## Rollout
1. Audit (integrator/thread-audit/): classify every thread entry point A/B/C.
2. Land A (report mode) + B + D with the spine; baseline the count.
3. Areas fix their B sites through the mailbox; reviews check against this brief.
4. Spine lands C; the ratchet reaches zero; lint switches to deny.
5. Lock removal where the lock only existed for host state (Mutex → RefCell on the runtime thread) follows naturally and simplifies the code the reviews kept flagging.
