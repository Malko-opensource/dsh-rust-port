
## Tunnel supervision, owner share operations, the liveshareShares Remote (third worker, 2026-12-12)

New modules (check crate first, then shared tree; shared `liveshare/mod.rs` needs `pub mod owner_share_operations; relay_fetch; share_remote; tunnel_supervision; viewer_capability_selection; viewer_channel;`):

| module | original | verification |
|---|---|---|
| `tunnel_supervision.rs` (+ `_tests.rs`, `test_frames/tunnel_supervision.json`) | host/tunnel-supervision.ts | recorder `liveshare/tests/rust-port/record-tunnel-supervision.spec.ts` (checks copy; unit-spec harness + fake worker, logging fetch stub, fake timers at 2026-01-01Z) → 14 scenarios replayed on tokio's paused clock (call log, console, results, worker start/stop); unit-spec helper cases; 2 live tests over `LiveTunnelWorkers` → `run_tunnel_worker` against a raw local Relay (publish + dispose, 403 refusal) |
| `relay_fetch.rs` | `RelayFetch` of relay-fetch.ts | trait + `ReqwestRelayFetch` (no proxy routing, no h2 idle guard; undici `fetch failed` causes for ECONNREFUSED/ECONNRESET/ETIMEDOUT/ENOTFOUND) |
| `viewer_channel.rs` | `ViewerRequest`/`parseViewerRequest`/`ViewerAnswer` of src/viewer-channel.ts | via the recorded viewer-request scenario (12 refused bodies, 5 accepted) |
| `viewer_capability_selection.rs` | host/viewer-capability-selection.ts | unit test + the setCapabilities spec cases |
| `owner_share_operations.rs` (+ `_tests.rs`) | host/owner-share-operations.ts | 25 tests = every case of owner-share-operations.spec.ts (spec doubles as Rust fakes; tunnel behind `OwnerTunnel`, implemented by `TunnelSupervision`) |
| `share_remote.rs` | host/share-remote.ts | `SERVICE`, `METHODS` (14), `call(ops, method, args)`; request readers unit-tested; dispatch test per method |

Traits the supervision reads: `RelayAuthority` (apply/forget/invalidate), `ViewerReadService` (answer, close_share), `SessionTitles`, `SupervisionHost` (callbacks, credential, persist, console), `RelayFetch`, `TunnelWorkerLauncher`. Operations: `OwnerTunnel`, `OwnerRelayAuthority` (readRelayAuthority, drivableModeOf), `ShareViewerRead` (closeShare, cancelPendingCalls), `OwnerOperationsHost`. Errors: `OperationError::{Remote(plugin_host::remote_error::RemoteError), Thrown(String)}`.

`gateway_driver.rs`: sockets behind `DriverSocket`/`Dialer` (`run_gateway_with`), select is `biased` with socket events first (an event stamped before a timer's due time is delivered before it even when both are ready in one poll — before, `select!` picked at random). Paused-clock test `a_pong_read_before_a_heartbeat_counts_when_the_loop_reaches_both_late` (pong stamped at +49.999 s, clock advanced past the +50 s heartbeat before the loop runs). `Clock::at(ms)` added for tests.

Not ported yet: share-host (apply/registration; needs below), share-operations is only the trait shape (done as the struct), relay-authority, viewer-read/fork/lifecycle/dispatch/access-policy, fork-enforcement, source-access, relay-h2-idle, viewer-assets, source-sessions (only `primary_session_id_of`), shareable catalog wiring.

### Share-host registration needs against plugin_host (for `liveshare-share-host`, share-host.ts)

1. Remote service `liveshareShares` (14 methods, positional arg 0 = request). `ServiceBridge` is `Send + Sync` and returns `BoxFuture<Result<Value, String>>`; the operations are `Rc` host state (thread policy). Need: a bridge that posts each call to `hostMailbox` (`Mailbox::request_async`) and runs `share_remote::call` on the runtime thread, and a structured failure so a `RemoteError { code: "liveshareShares/...", message, details }` reaches the gateway unchanged (today the bridge error is a `String`).
2. `inject = ['connection']`: HTTP route registration for the four owner routes (`OwnerHttpRoutes::handle(path, origin, body)`, POST, buffered body, request origin), also bridged onto the runtime thread.
3. Optional services read through `ctx.get` at use time: `typertGateway` (viewer stream contract), `remoteAccess` (`invalidate()`; `registerPolicy('share-viewer', policy)` inside `ctx.inject(['remoteAccess'], scope => …)` — a scoped inject API is needed), `typert.local` (platform Remote catalog → shareable catalog), `workspaceRegistry.list()`, `sessions` + `sessionTitle` (→ `SessionTitles`), `agents.get(id).ctx.effect(…)`; `ctx.reflect.get('launchEnvironment')` (proxy env for the Relay transport) and `ctx.reflect.get('pluginManager')` (bundle titles).
4. Events: `agent/created` (async; a throw must refuse the agent: source access + fork enforcement) and `agent/pre-step` as middleware (`next()` → decision `enter`/`reject`, messages with `source.principal`). `AgentCreated`/`AgentPreStep` exist; their listener signatures must allow async + reject.
5. Lifetime: `ctx.effect` for the owner-host claim release; the async disposer `apply` returns (`effect_async`): cancel turns, `tunnel.dispose(close viewer)`, close the Relay transport, release the claim.
6. Config: `ownerStateFile` / `LIVESHARE_OWNER_STATE_FILE`, `ownerCredentialFile` / `LIVESHARE_OWNER_CREDENTIAL_FILE`, `allowedSubjectIds`, `ownerIdentity*`; `LIVESHARE_VIEWER_DEBUG`.
7. Live wiring available now: `TunnelSupervision::new` with `LiveTunnelWorkers { client: relay_client(), clock: Clock::system(), warn }` and `ReqwestRelayFetch`; `OwnerShareOperations::new` with the supervision as `OwnerTunnel`; `TunnelSupervision` also covers the `OwnerRouteHost` tunnel passes (probe, claim, credentialForRelay, reregister, ownerIdentityStatus, factsFor claim).
