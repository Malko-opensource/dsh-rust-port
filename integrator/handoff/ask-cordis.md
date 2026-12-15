# ask-cordis (dsh-tool-ask-user + dsh-tool-cordis on plugin_host)

## 2026-12-15 (new Mac) — `ask_user_question`, `cordis_inspect` and the `cordisInspect` registry

Worker: ask-cordis. Check crate `~/factory/dsh-rust-port-checks/core-ask-cordis` (runtime/, tools/, desktop-core/ real copies of shared at 139194f9; desktop, node_modules, app, upstream, work, package*.json, progress.json, AGENTS.md, rust-toolchain.toml are symlinks to shared; `base/` holds the untouched shared src). Build dir `~/dsh-build/core-ask-cordis` (runtime target, binaries `dsh-a`, `dsh-final`).
Deliverable: `integrator/ask-cordis.patch` (9 files, `git apply --check -p1` clean on shared, includes the plugins/mod.rs registration lines).

### What was ported (runtime/src/plugins/ask_cordis/)
- `ask_user.rs` — `@deepseek-ai/dsh-tool-ask-user` (`name` tool-ask-user, inject tools+userQuestions). Config row resolved through `plugin_config::resolve` (the generated Schemastery declaration; error texts equal the original's). Legacy tool (default) and timed tool (`mode: timed`, `timeout` default 120, -1 = indefinite): projected parameters, descriptions, output schemas (legacy object / timed oneOf), execute over the existing `UserQuestionService::ask` / `ask_timed` (legacy: unkeyed request; timed: `wait {callId, timed: true}` via askTimed, `-1`: `wait {callId}` without timed), timeout and duplicate-id ToolArgsError checks before dispatch, pending result with the original's message, HarnessError → `{name, code}` info, compact JSON render, output validation. No card, no isConcurrencySafe, no prompt section (none in the original).
- `inspect.rs` — `CordisInspectRegistry` (`cordisInspect`, inspect-registry.ts): Host provider registration with manifest validation, directory `list()` (Host then Client, `{platform, ...manifest}`), Host queries (input/output schema validation, INSPECT_FAILED wrapping of uncoded errors, coded errors and cancellation pass through), mirrored Client manifest, Client query routing (`cordis/inspect-query` / `cordis/inspect-query-resolved` events, deadline with first failure diagnostic, cancellation, disposal → INSPECT_CLIENT_UNAVAILABLE, session check, one accepted success). `@deepseek-ai/dsh-cordis-host-runner` is served narrowed to this registry plus the five first-party Host providers (Service, Event, Config, Runtime, Tool); its Config (`clientInspectTimeoutMs`) is resolved through plugin_config.
- `catalog.rs` — `queryServiceApi` / `queryEventApi` / `referencedTypeClosure` over the already generated `literal_initializers::port_api_catalog_41a1ed3b601d` (SERVICE_API 127, EVENT_API 112, TYPE_API).
- `tool.rs` — `@deepseek-ai/dsh-tool-cordis` (`name` tool-cordis, inject tools+cordisInspect): schema, `{}` output schema (`type: json`), presentCall card and isConcurrencySafe guarded by argument validity, pretty JSON render (`JSON.stringify(v, null, 2)`).
- `runtime/src/plugins/ptc/registry/ts_types.rs`: `supported` (assertSupportedJsonSchema verdict) made `pub(crate)` for manifest validation.

### Tests and checks
- Recorder (pinned original, vitest): `core-ask-cordis/record/tools.record.ts` + `vitest.record.config.ts` (run from original-841f76d: `./node_modules/.bin/vitest run --config ../core-ask-cordis/record/vitest.record.config.ts`) → `testdata/expected.json` (schemas, output schemas, cards, concurrency verdicts, Config errors, directory, query results, full Service/Event catalog text, render).
- `cargo-q.sh test --offline --lib -- plugins::ask_cordis` → 20 passed.
- Mutations (`core-ask-cordis/mutations/mutate.py`, restored byte for byte and touched, checked with cmp against `mutations/pristine`): 21/21 caught (first run 20/21; "keep only the first Client failure" survived, a test was added).
- `check --lib --tests` clean, no warnings in the new module.
- Lib suite with both skips: 2457 passed, 11 failed (the known 11: desktop_profile build version, desktop_settings reload, 6 agentflow host, context baseline discovery, user_questions concurrent_answers (std::thread off-thread assert, pre-existing), spill private root), 78 ignored.
- Port tests (`node --test tools/port.test.mjs` in the check crate, inventory copied from shared): 615 tests, 571 pass, 0 fail.
- Thread policy (`node tools/thread-policy.mjs`): 210, equal to the baseline.

### Replay (snapshots/sdk; reports in core-ask-cordis/inventory/replay)
- `ask-cordis-a` (dsh-a): 11/48 (baseline 8). command-identity, permission-switch and desktop-context now pass. Every other scenario fails exactly as in schedule-final (tool-error-details/-scoped differ only by random message ids).
- desktop-ptc-context(-scoped) still fail at the system prompt, but ask_user_question/cordis_inspect no longer appear in the diff (other tools' PTC typings remain).
- `ask-cordis-final` (dsh-final, after the review fixes): 11/48, the same results as ask-cordis-a.

### GPT review (reviews/ask-cordis-r1.out, ask-cordis-r2.out)
- r1 BLOCKER Tool provider uses `ToolDefinition::to_json` instead of projectToolSchema → disputed (to_json is projectToolSchema's shape; recorded listTools output compared in tests); r2 accepted the dispute.
- r1 SF Client success settlement not atomic → fixed (validate and claim under one lock, `deliver` outside it).
- r1 SF manifest without `methods` accepted → fixed (refused, test).
- r2 SF request ids start at `inspect-2` → disputed: `next_request` starts at 0 and is incremented before formatting, so the first id is `inspect-1` (asserted in `client_queries_route_through_the_pages_and_settle_once`). No BLOCKER open.

### Known differences
- `dynamicCordisRunner` (dynamic Plugin definition, VM, Host/Client halves) is not provided; only the inspection registry of dsh-cordis-host-runner is ported.
- Config provider: live Config schema projection (`createConfigProjector`) is not ported; `listConfigs` fails with TOOL_CONTEXT_UNAVAILABLE ("Config inspection is not available in this build…").
- No Typert gateway: `syncInspectManifest` / `resolveInspectQuery` are Rust methods only, so no Client providers are ever listed (the SDK serves no browser anyway; on the desktop the original would route Client queries to the page).
- ask_user_question options: extra option fields (allowed by `additionalProperties: true`) are dropped, because the existing `AskUserQuestionOption` type has only label/description. The original passes them through to the answerer.
- A call without an Agent (`ToolContextUnavailableError`) cannot happen in the port (`ToolInvocation.agent` is required).
- A non-Error thrown value with no message reports its name instead of `String(value)`.

### Registration lines (runtime/src/plugins/mod.rs, in the patch)
```rust
pub mod ask_cordis;            // after `pub mod action_cards;`
// in served(), after schedule::plugin:
    // dsh-tool-ask-user, dsh-tool-cordis and the inspection registry of
    // dsh-cordis-host-runner (`cordisInspect` only; no dynamicCordisRunner).
    if let Some(plugin) = ask_cordis::plugin(name) {
        return Some(plugin);
    }
```

Build dirs: `~/dsh-build/core-ask-cordis` (runtime target, dsh-a, dsh-final). Delete after integration.
