# llm worker: DeepSeek model routes on plugin_host

## 2026-12-13 (new Mac) — dsh-llm-deepseek registration, -api-key, -account, deepseekAuth, llm-retry

Check crate: `dsh-rust-port-checks/core-llm` (real copy of `dsh-rust-port/runtime` and `tools/`; `runtime/target` →
`~/dsh-build/core-llm`). Patch: `integrator/llm.patch` (27 files, `git apply --check -p1` clean against
`~/factory/dsh-rust-port`; regenerate with `core-llm/mkpatch.sh`). Why: `briefs/desktop-on-plugin-host.md` Q1 (desktop
turns cannot move from LiveAgents onto `agent_loop` while no production model route exists on plugin_host).

### Packages → files (all under `runtime/src/plugins/llm_deepseek/`)
| original | port | notes |
|---|---|---|
| llm-deepseek `host.ts` (`registerDeepSeekProvider`, `createModelListingCache`), `adapter.ts` (`DeepSeekAdapter`) | `provider.rs` | adapter over the existing `deepseek_messages` (`prepare_messages`, `MessagesClient`, `MessagesCredential`); `MessagesTransport` seam (production `HttpTransport`) |
| llm-deepseek `config.ts`, `models.ts`, `defaults.ts`, `model-info.ts`, `listing-config.ts` | `config.rs` | `resolveAdapterOptions`, built-in catalog, `modelInfo`/`catalogModelInfo`, listing timing; retry policy via the shared `crate::llm_retry::Policy` |
| llm-deepseek `listing.ts` | `listing.rs` | `parseModelListing` (badges with ICU graphemes/properties), `requestModelListing` (reqwest, no redirects, deadline, abort) |
| llm-deepseek `listing-cache.ts`, `auth-headers.ts` | `listing_cache.rs` | single flight, credential-digest scope, deadline, background refresh, failing streak, invalidate, dispose (abort + drain) |
| llm-deepseek `listed-catalog.ts` | `listed_catalog.rs` | version gate (semver incl. prerelease), layering, overrides, refusals |
| `@deepseek-ai/dsh-llm-deepseek-api-key` | `api_key.rs` | route `deepseek-official`; plugin `ApiKeyRoute` (volatile whole config) |
| `@deepseek-ai/dsh-llm-deepseek-account` (+ `account-tasks.ts`) | `account.rs` | route `deepseek-account`; plugin `AccountRoute` |
| `@deepseek-ai/dsh-deepseek-auth` | `auth.rs` | service `deepseekAuth`; trait `DeepSeekAccount` + `DeepSeekAccountService` = the seam the unported `deepseekAccount` service fills |
| `@deepseek-ai/dsh-llm-retry` | `retry.rs` | `agent/request-error` waterfall + `llmRetry` projection |
| — | `mod.rs`, `testkit.rs` (cfg(test)), `fixtures/*.json` (recorded from the original) | `LlmError`, events `llm/models-updated`, `deepseek-account/signed-out`, `deepseek-account/model-sign-in-required` |

Small shared edits (in the patch): `deepseek_messages.rs` re-exports `anonymous_user_id` (`anonymous_id::for_home`,
now `pub(crate)`); `deepseek_messages/serialize.rs` adds `PreparedMessages::replace_body` (merged extension fields).

### Registration (in the patch; the integrator applies it)
`runtime/src/plugins/mod.rs`: `pub mod llm_deepseek;` after `pub mod llm_replay;`, and in `native()` right after the
`llm_replay::plugin(name)` arm:
```rust
    if let Some(plugin) = llm_deepseek::plugin(name) {
        return Some(plugin);
    }
```
It serves `@deepseek-ai/dsh-deepseek-auth`, `@deepseek-ai/dsh-llm-deepseek-api-key`, `@deepseek-ai/dsh-llm-deepseek-account`,
`@deepseek-ai/dsh-llm-retry`. No interim/captured entry served these names before (they were "no runtime in this build").
adapter-map entries (original → port, scope package): packages/llm/llm-deepseek/src → runtime/src/plugins/llm_deepseek
(provider/config/listing/listing_cache/listed_catalog); packages/llm/llm-deepseek-api-key/src → llm_deepseek/api_key.rs;
packages/llm/llm-deepseek-account/src → llm_deepseek/account.rs; packages/account/deepseek-auth/src →
llm_deepseek/auth.rs; packages/llm/llm-retry/src → llm_deepseek/retry.rs.

### SDK profile: how the routes coexist with llm_replay
`sdk_cli::run` composes the sdk profile (dsh-base + dsh-sdk-app + profile/home patches + each `--patch`) and mounts every
row through `SdkCatalog` → `NativeCatalog`. dsh-base carries `llm-retry`, `deepseek-account` (unported, stays "not
started"), `deepseek-auth`, `credentials`, `llm-deepseek` (api-key) and `llm-deepseek-account`. Every replay patch
(`snapshots/sdk/*/cordis.snapshot.yml`) disables the `llm-deepseek` (api-key) row and inserts `dsh-llm-replay`, whose
config registers route `deepseek-official`. So under the sdk profile: llm_replay alone serves `deepseek-official`; the
account plugin registers only `deepseek-account` (a different route; the llm registry looks routes up by id, and a later
registration of the same id would shadow, which cannot happen here because the api-key row is disabled); deepseek-auth is
a service nobody else injects yet; llm-retry only acts on a failed request whose registration carries `retryPolicy`
(llm_replay's carries one only when its config sets it; no sdk snapshot does). No network: the account route lists and
requests only with a released sign-in, and no `deepseekAccount` service exists, so discovery returns `[]` without a
listing request and a request fails `ACCOUNT_SIGN_IN_REQUIRED` before transport.

### How a desktop root selects the route
`DesktopRoot::mount` mounts `DesktopProfile::tree().rows()` (web template: dsh-base + dsh-web-app) through
`DesktopCatalog` → `NativeCatalog`, so the same rows start: `llm` gets adapters for `deepseek-official` (api-key route) and
`deepseek-account`. An Agent's turn calls `llm.stream(provider, model)` with its `ModelSelection` (`Agents::create_with`
`agent_options.provider/model`, `Agent::select_model`, else the profile default); `deepseek-official` resolves the key
per request through `deepseekAuth` → `credentials` (dsh-credentials-local: managed `$DSH_HOME/.credentials.yaml`, then
the launch environment) under `apiKeyEnv` (default `DEEPSEEK_API_KEY`); `Llm::list_models("deepseek-official")` is the
model picker (the official `/models` listing when the endpoint is the official API with the built-in catalog). For the
desktop switch: (a) the desktop's welcome flow must write the key where credentials-local reads it (today LiveAgents read
`desktop_welcome::credentials::Store`); (b) `deepseek-account` needs a `deepseekAccount` provider — an adapter over
`desktop_welcome` implementing `auth::DeepSeekAccount` (`resolve_request_credential`, `register_running_task_report`)
provided as `deepseekAccount`, or the dsh-deepseek-account port.

### Tests (check crate, `cargo-q.sh test --offline --manifest-path runtime/Cargo.toml --lib -- plugins::llm_deepseek`)
99 passed, 0 failed, 0 ignored. Expected data recorded from the original with `core-llm/record/record.ts`
(`tsx --tsconfig original-841f76d/tsconfig.base.json`): 78 listing bodies, 31 catalog resolutions + 3 refusals, 49 protocol
configs, 10 api-key and 9 account configs, 6 model infos, 4 retry policies × 18 delays. Original specs ported: deepseek-auth
destinations/candidates/authorize (all 31 cases); llm-deepseek listing (incl. loopback requestModelListing), listed-catalog,
listing-cache (11 of 21, paused time), model-info, built-in-catalog, extensions/provider-hooks (adapter boundary),
route-credential / official-route-turn (scripted transport + one loopback HTTP exchange through `HttpTransport`);
api-key discovery/listing/config; account provider/quota/signout/tasks/config; llm-retry retry (at the waterfall boundary;
the agent loop's own retry loop is the spine's), persistence (projection), executor config. No real network: loopback
servers and scripted transports/loaders only.
Mutations (`core-llm/mut/mutate.py`, each restored byte for byte, tree diffed against `mut/pre` afterwards): 23/23 caught
(auth order/destination/bearer, listing tool-mode, catalog gate and cap, config bound, cache single-flight/rescope/
admitted refresh, onRequestError mapping, revoked-before-dispatch, account task cancellation and QUOTA mapping, x-api-key
header, retry budget/over-cap/lifetime/step reset/drop guard, extension acceptance, idle classification and pre-transport
idle bound). M15 and M23 first survived; their tests were strengthened (policy-less captured callback; refresh held at its
credential lookup) and then caught them.
Shared crate: unchanged by this worker (nothing copied back). The check crate was re-synced to the current shared tree
(rsync, then the patch's four shared-file hunks) and `cargo-q.sh check --offline --manifest-path runtime/Cargo.toml --lib
--tests` exits 0 with the patch; the 99 module tests pass there. Full `--lib` run on that tree: 2246 ok; 12 failures that
fail identically without the patch (assistant_attempt, deepseek_messages::sse, desktop_profile build version,
desktop_settings startup reload, 6 agentflow host tests, context instructions baseline, permissions user_questions) and
2 tests that hang the same way (liveshare js_json deep_text, agentflow external_change); `plugins::spill` private_root
failed once in the full run and passes alone with the patch (flaky). desktop_profile/desktop_root/sdk_cli tests pass with
the patch except the pre-existing build-version failure.

### SDK replay
`node tools/original-replay.mjs run --port ~/factory/dsh-rust-port-checks/core-llm/dsh-llm --name llm-sdk-2 snapshots/sdk`
(from `~/factory/dsh-rust-port`; binary built in the check crate with the routes chained, after all review fixes):
**5/48, the same five scenarios as `inventory/replay/cycle2-landed.json`** (report `inventory/replay/llm-sdk-2.json`;
the first build gave the same in `llm-sdk.json`); no dsh process left afterwards. `account-provider-signout` still fails,
as before: its fixture intercepts `llm/stream` for `deepseek-account` in a local JS module, so the account adapter never
runs there.

### Known differences (each with a reason)
1. Request images: an image block for an image-capable model fails the request loudly (`INVALID_REQUEST`, nothing
   sent); text-only models get the original's "image omitted" placeholder. Reason: `request_images::prepare` needs
   `&LocalAttachments`, the `attachments` service is `dyn AttachmentStore` (ask A7). Files API upload/reuse
   (file-store, files-api, upload-index, request-files) is not ported.
2. `Adapter::model_info` is synchronous: it reports the current listing view (`options()`), not after a listing wait
   (`resolveModel` → `connect(signal)`). The stream path does wait (connect). Ask A1.
3. `listModels` failures reach callers as `MODEL_INFO_FAILED` with the original message (the registry's
   `Adapter::list_models` returns `String`); the original keeps the route's code (e.g. `INVALID_CREDENTIAL`). Ask A2.
4. No provider directory: `registerConfigurableProviders` (settingsNs, displayName) and the account route's override
   diagnostics on it are not published; `providerInfo` name is held but not exposed. Ask A3.
5. Account guidance (`deepseek-account/model-sign-in-required` on `agent/error`) matches the two sign-in texts because
   `agent/error` carries only the failure text. Ask A4.
6. Running account tasks are found by `agent.model_current().provider` (the selection), not the latest bound request
   context. Ask A5.
7. Extension acceptance (prepared fields and `on_accept` hooks) runs on the first decoded chunk, i.e. after the 2xx
   answer and its first SSE frame, not right after the headers (`MessagesStream` does not expose the 2xx point).
8. The retry policy is read per call from `options()`; the original re-registers on a volatile change. Same effect.
9. Shared `crate::llm_retry::Policy` lists `retryableCodes` sorted in the resolved policy object and words the
   empty-codes error differently; membership and the policy key equal the original's (pre-existing, not changed here).
10. `settings.configure({auto:false})` (registerDeepSeekProvider) is not called: no settings service on plugin_host.
11. The agent loop's `GenerateOptions.body` carries no `reasoningEffort`/`maxTokens` (agent options or resolveCallConfig);
    the adapter then uses the route defaults, so an explicit effort selection does not reach the request. Ask A6.
12. Idle bound before the first chunk: credential release and extension/request preparation run under one
    `streamIdleTimeoutMs` window, then `MessagesStream` applies its own window per demand; the original's single
    watchdog is pulsed across both, so the first chunk may take up to two windows here.

### Spine asks (plugin_host not widened)
- A1 `Adapter::resolve_model(provider, model, signal) -> BoxFuture<Result<ModelInfo, LlmFailure>>` (or a prepared call),
  so model info can wait for a listing as `prepareCall`/`resolveModel` do.
- A2 `Adapter::list_models` error as `LlmFailure` (code preserved).
- A3 provider directory on `Llm`: `register_configurable_providers` / `list_configurable_providers` with `replace`
  (settingsNs, settingsPath, displayName, error) and `provider_info`.
- A4 `agent/error` with the failure code (or the failure object).
- A5 `AgentHandle::request_context()` (latest bound request route).
- A6 agent_loop: put the resolved call config (`reasoningEffort`, `maxTokens`) into `GenerateOptions.body` as the
  original's `GenerateOptions` does.
- A7 attachments: a request-image bridge over `AttachmentStore` (or `AttachmentStore::local()`), to send images on this
  route; Files API port later.
- A8 `LlmModelsUpdated` (`llm/models-updated`, `Fn(&str)`) in `registries/llm.rs`; defined locally in
  `llm_deepseek/mod.rs` for now (same NAME and listener type, so a later move is compatible).

### Not ported
`@deepseek-ai/dsh-deepseek-account` (the `deepseekAccount` sign-in service; `auth.rs` defines the trait it must implement),
`@deepseek-ai/dsh-authorization`, llm-pi-ai, the Files API pieces of llm-deepseek, `runtime.spec.ts`/`serialize.spec.ts`/
`stream.spec.ts` (transport/serialization: covered by `deepseek_messages`' own tests).

### GPT review (gpt-review.sh, gpt-6-sol low)
- `reviews/llm.out` (round 1): BLOCKER retry.rs — a dropped recovery future never settled, so disposal could wait
  forever → fixed with a `Settled` drop guard; SHOULD-FIX provider.rs — a caller abort must not keep a non-idle
  `TIMEOUT` → fixed (`Failed::{Prepare, Request}`, only the idle watchdog's TIMEOUT survives an abort; prepare-phase
  failures keep their code with kind `aborted`). Verdict "integrate after blockers".
- `reviews/llm2.out` (round 2): BLOCKER provider.rs — the idle watchdog must also bound credential release and
  extension preparation → fixed (`tokio::time::timeout` over that phase); SHOULD-FIX listing_cache.rs — a timer-admitted
  refresh must join `pending` atomically → fixed. Verdict "integrate after blockers".
- `reviews/llm3.out` (round 3): all four FIXED, no further finding. Verdict **integrate**.
