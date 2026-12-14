# PTC and workflows (core-ptc) — handoff

## 2026-12-13 (new Mac) — first port of ptc-runtime, ptc-runtime-node, workflow, workflow-ptc, tool-workflow; tool-registry-ptc partial

Check crate: `~/factory/dsh-rust-port-checks/core-ptc` (real copy of `dsh-rust-port/runtime` without target; `runtime/target` → `~/dsh-build/core-ptc`; `tools/` real copy). Patch: `integrator/ptc.patch` (`git apply --check -p1` clean against `~/factory/dsh-rust-port`).

### Decision applied (E-199)
Model-written programs (PTC and workflows) run in a Node child exactly as the original runs them. The child executes the original's own runner, not a rewrite:
- `runtime/resources/ptc-runtime-node-process.js` = `packages/ptc-runtime/ptc-runtime-node/src/process-entry.ts` bundled with the original's tsdown (same options as its `tsdown.config.ts` `process` entry: esm, node, es2024, acorn/acorn-walk/birpc/dsh-subprocess-control inlined; only `node:` imports remain). Rebuild: `cd original-841f76d && DSH_ORIGINAL=$PWD DSH_PTC_OUT=<dir> ./node_modules/.bin/tsdown --config-loader native --config ../core-ptc/bundle/tsdown.ptc.config.ts`.
- `runtime/resources/workflow-ptc-guest.js` = the original's generated `WORKFLOW_GUEST_SOURCE` (guest-source.ts), verbatim.
- `runtime/resources/ptc-host-helper.mjs` (new, ~40 lines): one long-lived Node child for the two host-side JS services the original runs in its own process: `module.stripTypeScriptTypes` (execution.ts) and `new vm.Script` (workflow-ptc assertBodyParses).
Node is `$DSH_NODE` or `node` (PATH lookup), as `sdk_cli::js_host`. Absent Node fails loudly: a run returns `worker-exit` "PTC programs need Node.js (<cmd>): not found; set DSH_NODE or put node on PATH"; workflow start fails with the same text.

### Files (runtime/src/plugins/ptc/)
- `seam.rs` — dsh-ptc-runtime: PtcRuntime trait (`ptcRuntime` service = `Arc<dyn PtcRuntime>`), request/spec/result/failure types, reserved sets, PtcRuntimeError codes, PtcImage / inspectable resolution, StateOwner (object identity → unique id).
- `node/mod.rs` — NodePtcRuntime (index.ts) + NodeExecution (execution.ts) + plugin `@deepseek-ai/dsh-ptc-runtime-node` (inject fs, subprocess, sandbox, sandboxPolicy; `session/event` sandbox/mode listener; async disposal effect). `PtcHost` trait abstracts sandbox/sandboxPolicy/agents/logger.
- `node/config.rs` — config.ts, configuration.ts, launch.ts, resolveMode (instructions verified equal to the original via fixture).
- `node/worker.rs` — worker.ts ProgramWorker (+ bindings.ts validation, protocol.ts readProgramResult).
- `node/rpc.rs` — rpc.ts birpc-over-NDJSON host end. `node/process.rs` — the subprocess spawn the original requests (fd 7 control socket, DSH_SUBPROCESS_CONTROL=pipe, setsid group, TERM→KILL ladder). `node/policy.rs` — policy-processes.ts + a Latch. `node/wire.rs` — json-wire.ts host side, output-json.ts, output-ledger.ts. `node/carrier.rs` — Node lookup, bootstrap materialization, host helper.
- `workflow/mod.rs` — dsh-workflow seam: WorkflowEngine/WorkflowRun traits, codes, results, the six `workflow/*` Event types, contained emit.
- `workflow/engine.rs` — dsh-workflow-ptc: Config, validateMeta, assertBodyParses, PtcWorkflowRun (bindings begin/startChild/childResult/disposeChild/progress, drive/cancel/dispose/settle reaping), engine plugin (inject subagents, ptcRuntime, sandboxPolicy, workingDirectory). Children go through `subagents.startActivation` (ported subagent family) behind a `Children` seam.
- `workflow/tool.rs` — dsh-tool-workflow: tool (schema = the original's captured projection, renamed / run_in_background removed per config), prompt section `tool:<name>` order 2600, foreground run, background run via `jobs` (JobsService), durable `tool-workflow/*` records, job-ring mirror.
- `registry/` — dsh-tool-registry-ptc: `ts_types.rs` (jsonSchemaToTs, renderToolsSdk; equal to recorded original output), Config, ToolCallLimitExceeded message. The plugin fails loudly on apply listing the missing host APIs (it is `disabled: true` in the original base bundle).
- `fixtures/modes.json`, `fixtures/sdk.json` — recorded by running the original (`core-ptc/expected/record-*.ts` with tsx).

### Tests
`cargo-q.sh test --offline --lib plugins::ptc` → 32 passed (node 22 incl. 12 real-Node process cases, workflow 7 with the real guest in Node and a stub subagent provider, registry 3).
Mutations (`core-ptc/mutations/mutate.py`, restore checked with cmp against `*.orig` snapshots): 11/11 caught after adding a backslash byte-accounting case; one first mutant (`length > remaining`) was equivalent (decode fails later anyway) and was replaced.

### Registration (in the patch)
- `plugins/mod.rs`: `pub mod ptc;` and, before `interim::plugin`, `if let Some(plugin) = ptc::plugin(name) { return Some(plugin); }`.
- `plugins/captured.rs`: the `@deepseek-ai/dsh-tool-workflow` CapturedTools arm removed (the catalog entry `tools.workflow` stays: tool.rs reads its schema). CapturedTools becomes unused (left for the integrator to delete or keep).
- No adapter-map edits made; entries to add: packages/ptc-runtime/ptc-runtime → runtime/src/plugins/ptc/seam.rs; packages/ptc-runtime/ptc-runtime-node → runtime/src/plugins/ptc/node/ (+ resources/ptc-runtime-node-process.js, ptc-host-helper.mjs); packages/workflow/workflow → ptc/workflow/mod.rs; workflow-ptc → ptc/workflow/engine.rs (+ resources/workflow-ptc-guest.js); tool-workflow → ptc/workflow/tool.rs; core/tool-registry-ptc → ptc/registry/ (partial).

### Known differences
1. Unix only: the fd-7 control socket and group kill are POSIX; on Windows a run fails `worker-exit` ("PTC Node processes need a Unix host in this build").
2. `launch.kind: "embedded"` is rejected at load (no embedded Node carrier in the Rust binary).
3. The packaged bootstrap is written to `$TMPDIR/dsh-ptc-runtime-node-<sha256 prefix>/process.js` (the original maps its package's lib/process.js).
4. `registerEnvironmentInitializer` strips types at the first run instead of at registration (helper is async); a parse error surfaces then.
5. Lone UTF-16 surrogates in child frames become U+FFFD (Rust strings).
6. Error texts the original renders with `renderThrown` (a JS stack) are `Name: message` without frames.
7. Background workflow: the engine validates (async) before `jobs.start`, so a rejection registers no job — same observable result.
8. Prompt section `retirement` text is not registered (PromptSection has no field).
9. tool-registry-ptc is not functional (refuses to mount), see spine asks.
10. Every host-helper request (type stripping, workflow body compile) is bounded at 30 s; on expiry the helper is killed and the request fails loudly (the original strips synchronously in-process).
11. Executable lookup is synchronous PATH lookup without the confinement-time signal (original: ctx.subprocess.resolveExecutable with signal).

### Spine asks (host APIs missing; plugin_host not widened)
1. `subprocess`: `control: 'pipe'` channels and streaming stdout/stderr pipes (the PTC host launches its child itself meanwhile).
2. tool-registry-ptc: `tools.setRoot(registry)`; a nested ToolExecutionPipeline (exec.parent/rootCallId, per-subcall policy/approval/post-execute); `ToolDefinition.output.schema`; `ToolStep.declares` and step-scoped prompt text; `tools/ptc-dispatch-log` waterfall + `tool/ptc-dispatch(-start)` events.
3. PromptSection `retirement`.

### SDK replay
With the registration applied (`core-ptc/dsh-ptc`, `node tools/original-replay.mjs run --port ./dsh-ptc --name ptc-sdk snapshots/sdk` from core-ptc): 5/48, the same five as spine-newmac-teardown (bash-tool, max-tokens-continue, multi-turn, text-turn, V3 restore). The PTC scenarios (ptc-turn, ptc-turn-scoped, ptc-cancel, ptc-cancel-scoped, desktop-ptc-context, desktop-ptc-context-scoped, cua-run-code) stay failing: they need `run_code` from tool-registry-ptc (spine asks) and, for cua, the computer-use stack.

### Review (GPT, integrator/gpt-review.sh)
ptc → ptc7. Fixed: strip before deadline (r1), synchronous spawn on the runtime thread (r1), child stored before pipe checks (r1), RPC call/closure race and queued-byte reservation (r2), termination waiting on the helper (r3), unbounded helper requests (r4), helper timeout killing another request's helper / stale pid (r5), abandoned request restarting a helper (r6). Kept with reason: non-'q' frames ignored (birpc does the same, r1); retained admission is atomic on the single host thread (r5). Open r7 "BLOCKER": terminate awaits a confine that never resolves — the same as the original (terminate aborts the controller signal passed to confine, then awaits `starting`); a confine that ignores its signal hangs the original too. Last verdict line: "integrate after blockers" (r7, on that item).


## 2026-12-14 (new Mac) — tool-registry-ptc mounts and serves run_code (spine 10b); launcher on the piped spawn (spine 9)

Done by the spine worker (see handoff/spine.md, same date): `spine-B10b.patch` adds `plugins/ptc/registry/{program,calls,images,tests}.rs` + `fixtures/run-code.json`; `@deepseek-ai/dsh-tool-registry-ptc` now selects a run_code root with the PTC-only rule and the SDK section (disabled by default as in the original base bundle). The workflow tool and the bash tool report a nested call's root (`execute_in`). `spine-B9.patch` moves the Node child launch onto `plugins/shell/piped_spawn.rs` (`control: 'pipe'`, streaming stdout/stderr); `process.rs` keeps exited/terminate/aborted. Spine asks 1 and 2 of the 2026-12-13 section are answered; ask 3 (PromptSection retirement) is unchanged.

SDK snapshots after both patches: see the spine.md section (replay spine-B9i).

## 2026-12-14 (new Mac, later) — 10b/9 re-verified; PTC snapshot reasons

Same patches (`spine-B10b.patch`, `spine-B9.patch`), re-verified from a fresh work copy (see spine.md, section "re-verified from a fresh work copy"). All seven PTC SDK snapshots still fail, none for a registry reason: ptc-turn passes the session comparison and fails on the SDK text (ported tools have no `output_schema()`, `template_echo` from the TypeScript fixture plugin is not registered); ptc-turn-scoped additionally gets the per-call runtime because the port mounts both `ptc-runtime` rows where the original's loader keeps the later one; ptc-cancel(-scoped) need a `tools/result` bridge for JavaScript plugins; desktop-ptc-context(-scoped) show only desktop-context's differences; cua-run-code needs computer-use.
