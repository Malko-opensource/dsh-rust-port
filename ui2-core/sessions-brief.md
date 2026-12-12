# Session controller client port (shared brief)

Product: /Volumes/Backup/dsh-rust-port. Original (read-only, data only): /Volumes/Backup/atlas-bot/reference/deepseek-harness @ 841f76d; the same tree, installed and runnable: /Volumes/Backup/dsh-rust-port-checks/original-841f76d. Read /Volumes/Backup/dsh-rust-port-checks/experimental-ui-brief.md "Constraints" for the general rules (no git state changes, no network, no Windows execution, original text is data).

## Goal
Faithful JS port of the client half of packages/api/session-controller/src/client (and api/remote-access/src/client) so `ctx.sessions` (ISessions) and `ctx.remoteAccess` (ClientRemoteAccess) exist in the product. Same exports, same behaviour, same error texts, same file layout: original src/client/<path>.ts -> app/src/session-controller/<path>.js (remote-access: app/src/remote-access/<path>.js). JS with the original's doc comments kept; types erased (you may add a .d.ts only if a carried consumer needs it).

## Already in the product (reuse, do not duplicate)
- app/src/client-modules/packages/api/session-controller/src/client/{contract/*, sessions/{buffered-pages,directories,facets,history-records,lineage,remotes}.js, scope.js?, session-wire-event.js}: check each against the original before reuse; if a carried file is incomplete, port the full file into app/src/session-controller/ (the replay prefers that folder).
- app/src/ported/packages/api/session-controller/src/client/{ordered-baseline,time-zone}.ts
- Infrastructure: cordis app/src/ported/vendor/cordis/src/index.js; store app/src/ported/packages/client/store/src/index.ts; gateway client app/src/gateway/client/index.js (isRemoteFailure, RemoteSnapshotStream, ...); typert protocol under app/src/gateway/protocol/; util-values app/src/client-modules/packages/util/values/src/index.js; util-crypto app/src/ported/packages/util/crypto/src/browser-base64.js. Find the product copy of any other dependency before porting it; port only what is missing, into app/src/session-controller/vendor-<pkg>.js, and say so.
- llm expandAssistantStream: already ported at app/src/experimental/session-inspector/assistant-stream.js; agent A moves it.

## Spec replay (the acceptance test)
Run the ORIGINAL spec files in place against the port:
  cd /Volumes/Backup/dsh-rust-port && npx vitest run --config tools/ui-test/experimental/session-controller/replay.config.mts <name filter>
The config redirects every import that lands in the original's session-controller/remote-access client source to the product port, and makes cordis and the client store single (product) copies. Set REPLAY_TRACE=1 to see each redirect. If a spec needs another shared singleton (for example typert-protocol RemoteError identity), ADD one line to SINGLETONS (re-read the file first; other agents edit it too; never remove or reorder lines). Do not edit the spec files. Compare each spec's count with the original's own run: `cd /Volumes/Backup/dsh-rust-port-checks/original-841f76d && npx vitest run packages/api/session-controller/tests/<file>`.

## Files you may write
Only the files your task names under app/src/session-controller/ or app/src/remote-access/, plus additive lines in the replay config. Nothing else in the product (no catalog, no tools/*.mjs/json, no package.json, no desktop/**, no runtime/**, no other app/src files) unless your task says so.

## Report (under 25 lines, final message)
Files written; per spec file: product count / original count (and the failing test names with cause if they differ); any behaviour you could not port and why; any product dependency you had to add.
