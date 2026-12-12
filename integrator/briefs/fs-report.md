## fs core runtime worker: final report

All seven assigned packages are ported under `/Volumes/Backup/dsh-rust-port/runtime/src/plugins/fs/`. **35 tests pass** in the check crate, and 5 of 5 mutations were caught. Nothing outside `plugins/fs/` was edited, and nothing was committed. fs-sandbox is remaining, as instructed.

Two decisions for you before registering:
1. **`read_image` disappears from the tool list.** The captured entry lists `read_image` among the tool-fs tools. My port does not register it, because there is no attachments service. If you replace the captured entry now, `read_image` is gone from the tool list until attachments lands.
2. **The shared permissions tests don't compile.** `runtime/src/plugins/permissions/tests.rs` in the shared tree fails against the current `AgentHandle` trait: `StubSession` is missing `event_at`, `snapshot_events` and `status`. That is not my area. My check-crate farm mirrors that module with an empty `tests.rs` so my tests can run. The worker copy at core-permissions currently doesn't compile either: it uses `super::working_directory`, which its `mod.rs` doesn't declare.

### 1. What was ported (package → files)
- **fs (service):** `service.rs`. Covers FsError and its codes, errno classification, the FileSystem trait, and the `fs/write-intent`, `fs/edit-intent`, `fs/delete-intent` and `fs/observed` events with their dispatchers. `SandboxExecutionPolicy` and `SandboxMode` come from `crate::plugins::permissions::sandbox`.
- **fs-local:** `local.rs` and `local_tests.rs`. Covers fsio and win32 (ReplaceFileW, DACL copy, Windows errno mapping, Windows version and mode).
- **fs-observation-policy:** `observation.rs`.
- **fs-patch:** reuses the existing `crate::fs_patch` as is.
- **tool-fs:**
  - `tool_fs.rs`: config, read, write, edit, guidance.
  - `read_render.rs`
  - `patch.rs`: apply_patch plan, preflight, commit, value, render and meta.
  - `diff.rs`: computeHunkDiffs over a jsdiff port.
  - `sandbox.rs`: escalation over the permissions API.
  - `schema.rs`: argument validation, error rendering, `js_number`/`js_json`.
  - `paths.rs`: Node path, posix and win32.
- **tool-fs-search:** `search.rs` (search-core, glob, grep, presentation meta, rg resolution).
- **tool-str-replace-editor:** `str_replace.rs`.
- **Plugin dispatch:** `mod.rs`. Integration tests: `tests.rs`.

**Fixes made this round:**
- Search and tool meta now write integral numbers as `2`, not `2.0` (`schema::js_json`). Meta byte capping measures the same text.
- fs-local config errors now use the schemastery wording, e.g. `$.cwd expected string but got 5`.

### 2. Tests
Command, from `/Volumes/Backup/dsh-rust-port-checks/core-fs/runtime` after `sh ../farm.sh`:
`PATH=/opt/homebrew/bin:$PATH CARGO_TARGET_DIR=/Volumes/Backup/dsh-rust-port-checks/core-fs/target /Volumes/Backup/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib plugins::fs`

Result: **35 passed, 0 failed.** Log: `/Volumes/Backup/dsh-rust-port-checks/core-fs/test-pass.log`.

| Area | Tests |
|---|---|
| fs-local | 7 |
| paths | 2 |
| read_render | 3 |
| schema | 1 |
| service errno | 2 |
| str_replace unit | 1 |
| tool_fs | 2 |
| integration (`tests.rs`) | 17 |

The integration tests cover:
- recorded snapshots: fs-read, fs-read-window, fs-write-overwrite with fs-edit, write-create, fs-policy-reject, apply-patch-update/rejected/partial
- glob over cap and grep, against the real rg 1.18
- str_replace_editor spec cases
- the observation-policy spec
- tool definitions compared with `sdk-cli-catalog.json`
- search config errors and the glob command line
- Node-recorded jsdiff output (`core-fs/node/diff.json`)
- Node-recorded fs-patch parse and applyHunks output (`core-fs/node/patch.json`)

**Mutation check** (log `core-fs/mut.log`, then restored and verified with `cmp`):
- write intent ignoring an observation
- glob dropping `--no-ignore`
- editor line numbers off by one
- changed truncation suffix
- CRLF not restored on edit

All five were caught; 7 tests failed in total.

**Windows check:** the `win32` module, copied with stubbed crate paths into `core-fs/wincheck`, passes `cargo check --target x86_64-pc-windows-msvc` with windows-sys 0.61 (log `core-fs/wincheck.log`). The other `cfg(windows)` branches in `local.rs` and `service.rs` were only checked against source, not compiled for Windows.

**Snapshots not ported as tests:** fs-delete-recreate, fs-glob-sampling, fs-same-mode-empty-justification, fs-weaker-mode, fs-write-overwrite-bounded.

### 3. Registration lines (`plugins/mod.rs`)
- Add `pub mod fs;`
- Add `pub mod permissions;` (fs depends on it).
- In the native chain, before `interim::plugin(name)`:
  ```rust
  if let Some(plugin) = fs::plugin(name) {
      return Some(plugin);
  }
  ```
- `fs::plugin` serves five packages. The last two replace the captured entries in `captured.rs`:
  - `@deepseek-ai/dsh-fs-local` (inject `[]`, provides `fs`)
  - `@deepseek-ai/dsh-fs-observation-policy`
  - `@deepseek-ai/dsh-tool-str-replace-editor` (`tools`, `fs`)
  - `@deepseek-ai/dsh-tool-fs` (`tools`, `fs`, `systemPrompt`, `workingDirectory`)
  - `@deepseek-ai/dsh-tool-fs-search` (`tools`, `systemPrompt`, `workingDirectory`)
- The fs-sandbox catalog entry stays as it is.

### 4. SDK specs expected to change
- session: fs-*, apply-patch-*
- sdk: dynamic-tool-updates and system-prompt-in-history (real guidance sections and tool definitions instead of captured ones; `read_image` is missing)

### 5. Known differences, each with its reason
- **No `read_image` tool:** there is no attachments service.
- **Base and headless profiles have no `fs` provider:** fs-sandbox is remaining.
- **No subprocess service:** search runs rg itself with std::process (SIGTERM, then a grace period, then kill), and the `subprocess` inject is dropped.
- **rg path resolution is emulated:** the packaged `<exe>-rg` sidecar, otherwise `node_modules/@vscode/ripgrep-<platform>-<arch>`.
- **No spillStore:** over-cap search results say they "could not be saved" and keep the head.
- **Spill runs in the handler, not in tools/post-execute:** `direct-call.ts` is not ported.
- **No timeoutMs slot, `isConcurrencySafe`, `presentCall` or `presentResult`:** the host has no such hooks. As a result, `PatchValue.affected_paths` is unused (one dead-code warning).
- **tool/result has no error `{name, code}`:** the host has no field for it.
- **No prompt retirement:** the host doesn't support it.
- **`agent.cwd()` replaces `workingDirectory.ensure`:** the session worker's `WorkingDirectoryService` is not in the shared mod yet. Switch later.
- **Lone surrogates become U+FFFD:** Rust strings are UTF-8.
- **watch only on Windows:** as in the original's Windows-only branch.
- **Some Node errno message texts are approximated.**
- **Schemastery config errors are reproduced by hand.**

### 6. Blocked or remaining
- fs-sandbox (not mine).
- `read_image`, waiting on an attachments service.
- Subprocess, spillStore, `workingDirectory.ensure`, tool-result error info, prompt retirement, timeoutMs: each waits on its host service or slot.

### 7. Mismatches found in the existing partial ports
- **`read_tool`:**
  - Its native probe uses version "non-file" and `HostError::Other` instead of the original's errno-based classification (`fsErrorFromErrno`).
  - Its whitespace check uses `char::is_whitespace` instead of the original's trim set.
- **`fs_patch`:**
  - It has no tests of its own.
  - It strips CR before heredoc detection.
  - Its parse and apply output matches the Node recordings.
  - Its `WireNumber` serializes integral values as `2.0` where JS writes `2`.
- **`patch_tool`:** lacks `patchToolValue`, render and meta. My `patch.rs` adds them.
- **`read_image`, `image_store`, `fs_observation`, `file_address`, `workspace_files`, `leaf_modules`:** I did not compare these line by line, and they have few tests.

### 8. Adapter-map entries (original `packages/fs/…` → `runtime/src/plugins/fs/…`)
| Original | Port | Scope |
|---|---|---|
| `fs/src/{index,types,errno}.ts` | `service.rs` | full |
| `fs-local/src/{index,fsio,win32}.ts` | `local.rs` | full; Windows verified from source, win32 module type-checked |
| `fs-observation-policy/src/{index,types}.ts` | `observation.rs` | full |
| `fs-patch/src/*` | existing `runtime/src/fs_patch` | reused, differential-tested |
| `tool-fs/src/{index,read,read-target,session-cwd,write,edit,error,mutation-result}.ts` | `tool_fs.rs` | full except `read_image` |
| `tool-fs/src/read-render.ts` | `read_render.rs` | full |
| `tool-fs/src/{apply-patch,apply-patch-output,apply-patch-presentation}.ts`, `patch/*` | `patch.rs` | full except presentCall/presentResult |
| `tool-fs/src/diff.ts` | `diff.rs` | full |
| `tool-fs/src/sandbox.ts` | `sandbox.rs` | full |
| `tool-fs/src/{read-image,image-error}.ts` | — | blocked on attachments |
| `tool-fs-search/src/{index,search-core,glob,grep,presentation}.ts` | `search.rs` | full; spill in handler; `direct-call.ts` not ported |
| `tool-str-replace-editor/src/index.ts` | `str_replace.rs` | full except presentCall |

Shared helpers: `paths.rs` (Node path), `schema.rs` (`packages/core/tools` argument checks and error rendering).

### Check-crate files
Everything is in `/Volumes/Backup/dsh-rust-port-checks/core-fs/`:
- `farm.sh`
- `node/`: diff and patch recordings
- `test-pass.log`, `mut.log`, `wincheck/`, `wincheck.log`

`mut-backup/` is a leftover copy from the mutation run and can be deleted.