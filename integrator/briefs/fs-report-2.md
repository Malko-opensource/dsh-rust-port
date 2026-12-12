# fs worker report 2 (after fs3), 2026-12-12 — adapter-map rows (targets under runtime/src/)
New rows:
- packages/fs/fs/src/{index,types,errno}.ts → plugins/fs/service.rs (full)
- packages/fs/fs-local/src/win32.ts → plugins/fs/local.rs (full; win32 type-checked with stubs)
- packages/fs/fs-sandbox/src/{index,containment}.ts → plugins/fs/fs_sandbox.rs (full)
- packages/fs/fs-patch/src/types.ts → fs_patch/contract.rs (full)
- packages/fs/tool-fs/src/{write,edit,mutation-result}.ts → plugins/fs/tool_fs.rs (full)
- packages/fs/tool-fs/src/{apply-patch,apply-patch-output,apply-patch-presentation}.ts, patch/types.ts → plugins/fs/patch.rs (partial: no presentCall/presentResult, no canonical value)
- packages/fs/tool-fs/src/diff.ts → plugins/fs/diff.rs (full)
- packages/fs/tool-fs/src/sandbox.ts → plugins/fs/sandbox.rs (full)
- packages/fs/tool-fs-search/src/{index,search-core,glob,grep,presentation}.ts → plugins/fs/search.rs (partial: deadline in handler ask 37, spill in handler ask 20)
- packages/fs/tool-fs-search/src/direct-call.ts → plugins/fs/search.rs settle_search (partial, ask 20)
- packages/fs/tool-str-replace-editor/src/index.ts → plugins/fs/str_replace.rs (full except presentCall)
- packages/attachment/attachment/src/{types,brand}.ts → plugins/attachments/mod.rs (partial: streams, admitPromptContent)
Add targets to existing rows:
- fs-local/src/{index,fsio}.ts += plugins/fs/local.rs, plugins/fs/watch.rs
- fs-observation-policy/src/{index,types}.ts += plugins/fs/observation.rs
- tool-fs/src/{index,read,read-target,session-cwd,error}.ts += plugins/fs/tool_fs.rs
- tool-fs/src/read-render.ts += plugins/fs/read_render.rs
- tool-fs/src/read-image.ts += plugins/fs/read_image.rs
- attachment/attachment/src/index.ts += plugins/attachments/mod.rs
- attachment-local/src/index.ts += plugins/attachments/local.rs
Shared helpers (attach to a row): plugins/fs/paths.rs, plugins/fs/schema.rs (mcp/args.rs duplicates schema.rs — dedupe at registration).
Known differences: deadline always armed (37); error identity not persisted (4); spill before post-execute (20); no concurrency/presentation fields, prompt retirement, canonical patch value (4/5/10); lone surrogates → U+FFFD (48); read_image refuses every model until llm inputModalities (D); attachment streams/admitPromptContent not on the seam; workingDirectory.ensure from session cwd; some errno texts approximated.
