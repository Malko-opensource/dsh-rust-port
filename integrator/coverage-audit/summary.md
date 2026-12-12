# DSH port coverage audit (original 841f76d)

Read-only audit, 2026-12-12. 419 original packages with a non-empty `src` (`packages/<group>/<pkg>/src`), 695,520 src lines (ts/tsx/js/mjs/svelte/css; `*.spec.*` and `*.test.*` excluded). Per-package rows: `packages.csv` (same folder).

## Counts per class

| class | packages | src lines | % lines | client pkgs | runtime pkgs | desktop / experimental / outside |
|---|---:|---:|---:|---:|---:|---|
| PORTED-MAPPED | 125 | 298,061 | 42.9 | 44 | 81 | 115 / 1 / 9 |
| PORTED-UNMAPPED | 163 | 289,872 | 41.7 | 46 | 117 | 112 / 40 / 11 |
| IN-PROGRESS | 55 | 24,622 | 3.5 | 0 | 55 | 11 / 36 / 8 |
| NOT-NEEDED | 9 | 15,121 | 2.2 | 0 | 9 | 1 / 0 / 8 |
| UNOWNED | 67 | 67,844 | 9.8 | 0 | 67 | 35 / 2 / 30 |
| total | 419 | 695,520 | 100 | 90 | 329 | |

Scope comes from `dsh-rust-port/inventory/ship-scope.json` (desktopPackages / experimental list; anything else is "outside").

## How the classes were decided

- PORTED-MAPPED: at least one `tools/adapter-map.json` row whose path is under the package.
- PORTED-UNMAPPED: no rows, but the shared tree has a real port: a Rust/JS/Svelte file that cites `packages/<group>/<pkg>` or names the npm package in its module doc (in files citing at most 3 packages), a module/dir named after the package, or a mirror under `app/src/{ported,client-modules,projected-ui,client-controls}/packages/<group>/<pkg>`. Generated per-fragment files (`port_*_<hash>.rs`, `error_classes/`, `import_modules/`, `data_closures/` and the like), `app/src/gateway/{declarations,remotes}` stubs and `client-types` .d.ts copies do not count. Some rows are partial; the evidence column says so.
- IN-PROGRESS: no shared port, but a worker check area holds a port (`<area>/runtime/src/...`) or a brief/handoff/todo names it as work (assigned, remaining, or "not started").
- NOT-NEEDED: test-support group, the typert code generator, and bundles whose `src` is only `export {}` (their content is `cordis.patch.yml`, read as data).
- Hand corrections: name matches dropped for core/scope -> session-controller scope.js, sdk/client, typert/loader, team/agent-team (UI dir only). Note-only hits dropped where the note only lists the package as a referenceInput or says "skip" (llm-pi-ai, llm-deepseek-account, authentication-desktop, session-title-llm, session-title-first-prompt-llm, tool-schedule, sdk/client). Ports added by reading: core/scope (plugin_host/context.rs, partial), boot/cmdline (sdk_cli.rs, partial), llm/deepseek-llm-api-extensions (plugins/core.rs), util/timeout and util/http-proxy (partial).

Caveat: 7 runtime packages (17,042 lines) count as PORTED-UNMAPPED only through a JS/TS mirror, with no Rust port found: extensions/cordis-client-runner, session-query/session-log-export, host/open-in-app, api/job-controller, util/plugin-market-index, session/message-quotes, shared-texture/shared-texture. If the Rust side is required, treat them as open.

## UNOWNED (67 packages, 67,844 lines), by size

| package | lines | scope | kind | importers (value/all) | what it does |
|---|---:|---|---|---:|---|
| extensions/cordis-host-runner | 16,990 | desktop | runtime | 1/1 | Dynamic package definition registry, host-half sandbox lifecycle, and invoke handler table for model-mounted dual-half packages — note: generated fragments only: runtime/src/error_classes/port_guard_ac63fff0d692.rs |
| experimental/im | 6,876 | experimental | runtime | 0/1 | Platform-neutral IM host: intake, message store, im/message waterfall, hosted sessions, send funnel and output renderers — note: generated fragments only: runtime/src/data_closures/port_schema_d7917c3d8d13.rs |
| llm/llm-pi-ai | 5,052 | desktop | runtime | 0/0 | pi-ai-backed DeepSeek adapter for the DeepSeek Harness LLM seam (design-verification twin of dsh-llm-deepseek) — note: only a referenceInput of the proposed apps/desktop/src/main.ts row; generated fragments only: runtime/src/error_classes/port_catalog_ba6163cbeab7.rs |
| ptc-runtime/ptc-runtime-node | 4,129 | desktop | runtime | 1/1 | Node PTC execution with async function, REPL, scoped REPL and VM Script evaluators and optional retained state |
| boot/plugin-market | 2,061 | outside | runtime | 1/2 | Configured plugin market indexes for the Web Discover page and the plugin_market agent tool — note: generated fragments only: runtime/src/error_classes/port_error_00a77e0fa810.rs |
| acp/acp | 1,786 | outside | runtime | 0/0 | Automation-only Agent Client Protocol server for driving DeepSeek Harness agents over JSON-RPC stdio — note: generated fragments only: runtime/src/error_classes/port_content_12626bb9f4d1.rs |
| session-query/session-query-sqlite | 1,782 | desktop | runtime | 0/0 | Concrete ctx.sessionQuery backend with SQLite FTS5 search |
| lsp/lsp-stdio | 1,757 | outside | runtime | 0/0 | Generic stdio language-server provider for the DeepSeek Harness LSP capability seam (ctx.lsp) — spawns configured servers, translates JSON-RPC, and serves transient-open goToDefinition/findReferences/goToImplementation/hover queries in the host filesystem namespace |
| core/tool-registry-ptc | 1,733 | desktop | runtime | 1/11 | PTC program execution, tool bindings, and generated SDK prompts — note: generated fragments only: runtime/src/error_classes/port_errors_8d26b93b3f54.rs |
| ssh/ssh | 1,527 | outside | runtime | 0/0 | Shared OpenSSH connection and versioned POSIX remote helper |
| sdk/client | 1,446 | outside | runtime | 1/1 | TypeScript client SDK for driving a DeepSeek Harness runtime subprocess over stdio JSON-RPC: the DeepSeekHarness high-level turns API and the lower-level HarnessClient — note: subagent handoff: "No Rust sdk-client exists" (blocks subagent-dsh-sdk); no owner; generated fragments only: runtime/src/error_classes/port_client_dcf93315b355.rs |
| workflow/workflow-ptc | 1,355 | desktop | runtime | 0/0 | Workflow orchestration in the shared sandboxed Node PTC runtime — note: generated fragments only: runtime/src/error_classes/port_realm_647421d87f67.rs |
| deliverables/workspace-changes | 1,320 | desktop | runtime | 0/1 | Per-turn workspace file changes recorded from git working-tree snapshots and whole-file captures, with per-file comparisons, for the DeepSeek Harness |
| team/agent-team | 1,115 | desktop | runtime | 1/3 | Shared task DAG and change waits for subagent trees — note: only the UI half (ui-agent-team -> app/src/agent-team) is ported; runtime package has gateway stubs only; generated fragments only: runtime/src/error_classes/port_error_5fb6d512c566.rs |
| connector/dingtalk | 1,006 | outside | runtime | 0/2 | DingTalk plugin: the official dws CLI with its skills, and sign-in from the Plugins page — note: generated fragments only: runtime/src/import_modules/port_index_08a27acd4727.rs |
| connector/feishu | 981 | outside | runtime | 0/2 | Feishu plugin: the official lark-cli with its embedded skills, and account connection from the Plugins page — note: generated fragments only: runtime/src/import_modules/port_index_d3364b12cc59.rs |
| bundle/headless | 978 | outside | runtime | 0/1 | The dsh one-shot bundle: a direct core Agent/Session runner over dsh-base with no Host, HTTP, or browser layer |
| connector/cli-account | 886 | desktop | runtime | 0/0 | Host Service of CLI app plugins: each plugin registers its third-party CLI and account, and the Service gives the model the CLI's absolute path, runs one account operation at a time, and shows the account on the Plugins page |
| experimental/translator | 825 | experimental | runtime | 1/1 | Machine translation with reusable Session results — note: generated fragments only: runtime/src/error_classes/port_error_3df723df62b1.rs |
| document/tool-document | 791 | outside | runtime | 0/0 | Model-facing Office tools for rendering, converting, and recalculating documents — note: generated fragments only: runtime/src/error_classes/port_error_2075a32353ae.rs |
| host/directory-picker-native | 781 | outside | runtime | 0/1 | Native-OS-chooser backend of the directory-picker seam for the DeepSeek Harness web GUI host |
| connector/tencent-meeting | 663 | outside | runtime | 0/2 | Tencent Meeting plugin: the official tmeet with its skill, and account connection from the Plugins page — note: generated fragments only: runtime/src/import_modules/port_index_bf9b5b08d845.rs |
| session/session-telemetry-otel | 661 | desktop | runtime | 0/0 | Feedback-authorized Session logs over byte-bounded OpenTelemetry HTTP requests — note: generated fragments only: runtime/src/import_modules/port_index_7008b81354f5.rs |
| host/authentication-token | 629 | desktop | runtime | 0/0 | Default token authentication provider and HTTP cookie exchange |
| workflow/tool-workflow | 621 | desktop | runtime | 0/1 | Model-facing workflow tool: run a JavaScript orchestration script over ctx.workflowEngine |
| connector/wecom | 609 | outside | runtime | 0/2 | WeCom plugin: the official wecom-cli with its skills, and authorization from the Plugins page — note: generated fragments only: runtime/src/import_modules/port_index_8726ac71a705.rs |
| telemetry/otel | 553 | desktop | runtime | 0/0 | Cordis service for independent ordinary-event and byte-bounded Session-log OTLP channels |
| credentials/authorization | 541 | desktop | runtime | 0/2 | Authorization seam (ctx.authorization): plugin-owned flows that obtain a credential through a conversation with the human — note: generated fragments only: runtime/src/error_classes/port_index_c5c87e747870.rs |
| connector/upstream-skills | 514 | desktop | runtime | 0/0 | Host Service of CLI app plugins: each plugin registers its entry skill and a pinned directory of the vendor's GitHub repository, and the Service downloads that directory into the DSH cache and lists the entry skill over it |
| typert/loader | 507 | desktop | runtime | 0/0 | Loader integration for generated Typert package contributions |
| schedule/tool-schedule | 492 | outside | runtime | 0/0 | Model-facing scheduled task tools (schedule_create, schedule_list, schedule_view, schedule_edit) over the Host ctx.schedule service — note: client-ui-sweep: host-only, not needed for UI; no runtime owner |
| session/session-telemetry | 479 | desktop | runtime | 0/0 | SessionTelemetryBackend seam for the DeepSeek Harness: session-event capture, projection, redaction, and handoff to a reporting backend |
| lsp/tool-lsp | 439 | outside | runtime | 0/0 | Model-facing lsp tool over the DeepSeek Harness LSP capability seam (ctx.lsp) — one read-only tool with goToDefinition/findReferences/goToImplementation/hover operations, one-based UTF-16 cursor coordinates, bounded location rendering, and hover normalization |
| bundle/web-app | 428 | desktop | runtime | 0/4 | The dsh browser-surface bundle: the web patch layer over dsh-base plus the runtime glue plugin (frontend dist serving, bash runtime variables, URL line) — note: referenceInput of proposed main.ts row; read as data by runtime/src/package_resources.rs |
| workflow/workflow | 397 | desktop | runtime | 0/2 | Workflow capability seam: ctx.workflowEngine service, run vocabulary, and workflow/* events |
| ptc-runtime/ptc-runtime | 391 | desktop | runtime | 0/1 | Abstract PTC execution seam (ctx.ptcRuntime) for the DeepSeek Harness — note: generated fragments only: runtime/src/error_classes/port_index_289f2c51b6fd.rs |
| ssh/subprocess-ssh | 345 | outside | runtime | 0/0 | Subprocess and terminal provider over the shared POSIX SSH helper |
| interaction/tool-ask-user | 332 | outside | runtime | 0/0 | Model-facing ask_user_question tool over the ctx.userQuestions seam |
| lsp/lsp | 320 | outside | runtime | 0/0 | Abstract LSP capability seam (ctx.lsp) for the DeepSeek Harness — language-server provider registry keyed by branded id and extension mapping, order-independent per-query selection, normalized definition/references/implementation/hover requests and results, and the LspError taxonomy — note: generated fragments only: runtime/src/error_classes/port_index_e76e2b0a0eaf.rs |
| session/session-stats | 299 | desktop | runtime | 0/2 | Whole-log conversation counts and wall times projection (sessionStats) for the DeepSeek Harness |
| session/session-title-llm | 291 | desktop | runtime | 1/1 | Shared LLM generation policy for DeepSeek Harness session-title providers — note: leaf handoff: skipped (sdk-app disables it) |
| llm/llm-deepseek-account | 272 | desktop | runtime | 0/0 | DeepSeek account provider authentication and discovery — note: only a referenceInput of the proposed apps/desktop/src/main.ts row |
| team/tool-agent-team | 258 | desktop | runtime | 0/0 | Scoped model-facing Agent Teams tools over ctx.agentTeams |
| connector/tencent-docs | 235 | outside | runtime | 0/2 | Tencent Docs plugin: Tencent Docs' hosted MCP server, authorized through the shared MCP manager — note: generated fragments only: runtime/src/import_modules/port_index_53482b71149f.rs |
| connector/linear | 234 | outside | runtime | 0/2 | Linear plugin: Linear's hosted MCP server, authorized through the shared MCP manager — note: generated fragments only: runtime/src/import_modules/port_index_f0d8c3b86451.rs |
| llm/plugin-package-inventory-deepseek | 233 | desktop | runtime | 0/0 | Active Loader-backed plugin package inventory for official DeepSeek LLM API requests |
| connector/notion | 232 | outside | runtime | 0/2 | Notion plugin: Notion's hosted MCP server, authorized through the shared MCP manager — note: generated fragments only: runtime/src/import_modules/port_index_44e58ad363fd.rs |
| session-query/tool-session-list | 223 | outside | runtime | 0/0 | Read-only paginated Workspace and Session metadata tools |
| session/session-title-first-prompt-llm | 166 | desktop | runtime | 0/0 | First-message LLM provider plugin for DeepSeek Harness session titles — note: leaf handoff: skipped (no SDK profile composes it) |
| host/frontend-static | 153 | desktop | runtime | 0/1 | SPA dist server for the Web shell: owns the webserver fallback seat, serving explicit index entries and static assets with traversal rejection and 404 misses |
| ssh/fs-ssh | 136 | outside | runtime | 0/0 | Filesystem provider over the shared POSIX SSH helper |
| session/tool-session-control | 130 | desktop | runtime | 0/0 | Send model-authored messages to ordinary Web Sessions with acceptance receipts — note: generated fragments only: runtime/src/error_classes/port_index_016eb8766d3a.rs |
| deliverables/tool-present | 127 | outside | runtime | 0/1 | Explicit workspace file delivery declarations for the DeepSeek Harness |
| host/product-telemetry-otel | 121 | desktop | runtime | 0/1 | Explicit product usage events exported through OpenTelemetry HTTP logs |
| session/session-checkpoint-policy | 83 | desktop | runtime | 0/0 | Semantic session durability checkpoints before model requests and tool side effects |
| extensions/tool-cordis | 72 | outside | runtime | 0/0 | Read-only runtime API inspection for Harness plugin development |
| preset/persona | 67 | outside | runtime | 0/0 | Composition-authored deployment persona section for the DeepSeek Harness |
| computer-use/computer-use | 65 | outside | runtime | 0/3 | Exclusive named computer-use provider registration |
| util/chunked-list | 58 | desktop | runtime | 1/1 | Persistent append-only chunked lists with bounded copying and JSON checkpoint validation |
| core/agent-tool-presentation | 54 | outside | runtime | 0/0 | Deprecated tool presentation selector; use dsh-tool-registry-native or dsh-tool-registry-ptc directly |
| bundle/acp-app | 48 | outside | runtime | 0/1 | The dsh ACP profile bundle: automation-only JSON-RPC stdio and process lifecycle over dsh-base |
| host/authentication-desktop | 42 | desktop | runtime | 0/0 | Desktop private-channel authentication provider — note: only a referenceInput of the proposed apps/desktop/src/main.ts row |
| ssh/ssh-helper-runtime | 39 | outside | runtime | 0/0 | Private executable carrier for the POSIX SSH helper and managed workers |
| ssh/sandbox-ssh | 33 | outside | runtime | 0/0 | Remote POSIX sandbox argv provider over the shared SSH helper |
| deliverables/deliverable-file-references | 31 | desktop | runtime | 0/0 | Shared model guidance for file links and deliverables across DeepSeek Harness hosts |
| util/lazy-require | 24 | desktop | runtime | 6/6 | Caller-relative, success-cached lazy loading for CommonJS-compatible Host dependencies |
| core/tool-registry-native | 20 | desktop | runtime | 0/0 | Native tool registry plugin |

## Highest priority: UNOWNED packages imported by ported or in-progress packages (32)

Importers = PORTED-* / IN-PROGRESS packages whose original `src` (tests excluded) imports `@deepseek-ai/dsh-<pkg>`. "value" = importers with at least one non-type import (runtime dependency); type-only importers need the types, not the code. Sorted by value importers.

- **util/lazy-require** (24 lines, desktop): 6 value / 6 total — value: api/terminal-controller, attachment/attachment-local, sandbox/sandbox-windows-acl, subprocess/subprocess-local, subprocess/win32-process, terminal/terminal-bash
- **core/tool-registry-ptc** (1,733 lines, desktop): 1 value / 11 total — value: experimental/cua; type-only: client/ui-chat, client/ui-plan, client/ui-tool, client/ui-trajectory …
- **team/agent-team** (1,115 lines, desktop): 1 value / 3 total — value: api/remotes; type-only: client/ui-agent-team, subagent/tool-subagent-control
- **boot/plugin-market** (2,061 lines, outside): 1 value / 2 total — value: api/remotes; type-only: client/ui-plugin-market
- **extensions/cordis-host-runner** (16,990 lines, desktop): 1 value / 1 total — value: api/remotes
- **ptc-runtime/ptc-runtime-node** (4,129 lines, desktop): 1 value / 1 total — value: experimental/cua
- **sdk/client** (1,446 lines, outside): 1 value / 1 total — value: subagent/subagent-dsh-sdk
- **experimental/translator** (825 lines, experimental): 1 value / 1 total — value: experimental/client-ui-cot-translation
- **session/session-title-llm** (291 lines, desktop): 1 value / 1 total — value: experimental/session-title-all-prompts-llm
- **util/chunked-list** (58 lines, desktop): 1 value / 1 total — value: subagent/subagent
- **bundle/web-app** (428 lines, desktop): 0 value / 4 total — value: none; type-only: client/remote-connection, context/harness-dev-context, test-support/client-runtime, util/official-bundles
- **computer-use/computer-use** (65 lines, outside): 0 value / 3 total — value: none; type-only: experimental/computer-use-cua-driver-mcp, experimental/computer-use-cua-driver-native, experimental/cua
- **connector/dingtalk** (1,006 lines, outside): 0 value / 2 total — value: none; type-only: experimental/client-ui-connectors, util/official-bundles
- **connector/feishu** (981 lines, outside): 0 value / 2 total — value: none; type-only: experimental/client-ui-connectors, util/official-bundles
- **connector/tencent-meeting** (663 lines, outside): 0 value / 2 total — value: none; type-only: experimental/client-ui-connectors, util/official-bundles
- **connector/wecom** (609 lines, outside): 0 value / 2 total — value: none; type-only: experimental/client-ui-connectors, util/official-bundles
- **credentials/authorization** (541 lines, desktop): 0 value / 2 total — value: none; type-only: account/deepseek-account, mcp/mcp-client
- **workflow/workflow** (397 lines, desktop): 0 value / 2 total — value: none; type-only: client/ui-workflow-run, experimental/tool-ralph
- **session/session-stats** (299 lines, desktop): 0 value / 2 total — value: none; type-only: client/ui-chat, experimental/client-ui-stats
- **connector/tencent-docs** (235 lines, outside): 0 value / 2 total — value: none; type-only: experimental/client-ui-connectors, util/official-bundles
- **connector/linear** (234 lines, outside): 0 value / 2 total — value: none; type-only: experimental/client-ui-connectors, util/official-bundles
- **connector/notion** (232 lines, outside): 0 value / 2 total — value: none; type-only: experimental/client-ui-connectors, util/official-bundles
- **experimental/im** (6,876 lines, experimental): 0 value / 1 total — value: none; type-only: experimental/im-session-commands
- **deliverables/workspace-changes** (1,320 lines, desktop): 0 value / 1 total — value: none; type-only: client/ui-deliverables
- **bundle/headless** (978 lines, outside): 0 value / 1 total — value: none; type-only: util/official-bundles
- **host/directory-picker-native** (781 lines, outside): 0 value / 1 total — value: none; type-only: host/directory-picker-auto
- **workflow/tool-workflow** (621 lines, desktop): 0 value / 1 total — value: none; type-only: client/ui-workflow-run
- **ptc-runtime/ptc-runtime** (391 lines, desktop): 0 value / 1 total — value: none; type-only: experimental/cua
- **host/frontend-static** (153 lines, desktop): 0 value / 1 total — value: none; type-only: util/official-bundles
- **deliverables/tool-present** (127 lines, outside): 0 value / 1 total — value: none; type-only: client/ui-deliverables
- **host/product-telemetry-otel** (121 lines, desktop): 0 value / 1 total — value: none; type-only: client/product-analytics
- **bundle/acp-app** (48 lines, outside): 0 value / 1 total — value: none; type-only: util/official-bundles

