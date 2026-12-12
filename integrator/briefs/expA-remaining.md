# Experimental worker A: what remains (handoff, 2026-12-12, integrate-ready after Codex a9)

Worker A stopped after Codex review a3 at the coordinator's request, then fixed the a4 to a9 blockers and should-fixes. Capacity moved to the core runtime.

- Every a3 to a9 blocker and should-fix is done and in the shared tree (see "Codex a4 fixes" and "State at handoff").
- Liveshare part 2 stopped part-way.
- The original is pinned at `/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/`.
- The brief is `/Volumes/Backup/dsh-rust-port-checks/experimental-brief.md`.
- `packages/experimental/inspector` is out of scope by instruction.

## Liveshare modules that are written but NOT in the shared tree

The 11 modules sit in the shared tree's folder, `runtime/src/experimental/liveshare/`, but the shared `liveshare/mod.rs` does not declare them, so they are not compiled there. Only the private check crate registers them. It is at `/Volumes/Backup/dsh-rust-port-checks/expA-liveshare/runtime/`, and its `liveshare/mod.rs` declares them. That crate builds and passes its tests. Its `environment/mod.rs` has `mod tests` commented out, because another worker's environment tests did not build.

To adopt the modules:
1. Add these `pub mod` lines to the shared `liveshare/mod.rs`: `bundle_titles`, `fork_registry`, `fork_tool_guard`, `owner_authorization`, `owner_credential_file`, `owner_host_claim`, `owner_persistence`, `owner_types`, `random`, `shareable_catalog`, `wire_json`. Also add `#[cfg(test)] mod deep_input_tests;` (the a6 harness; it needs the modules above).
2. Run one `cargo check`.
3. Have Codex review the modules.

There are about 4,100 lines in total, with 29 tests (plus a4 cases inside them). All pass in the check crate (`experimental::liveshare::` has 43 tests in total there, including the a6 harness).

| module | original | tests (spec ported) |
|---|---|---|
| `owner_authorization.rs` | host/owner-authorization.ts | 4 (host-owner-authorization.spec.ts, all cases) |
| `owner_persistence.rs` + `owner_types.rs` | owner-persistence.ts, owner-types.ts | 3 (owner-persistence.spec.ts, all cases) |
| `owner_credential_file.rs` | owner-credential-file.ts | 3 (host-owner-credential-file.spec.ts) |
| `owner_host_claim.rs` | owner-host-claim.ts | 5 (owner-host-claim.spec.ts; EPERM mock case not ported) |
| `fork_registry.rs` | fork-registry.ts | 5 (readonly-fork-registry.spec.ts + about half of fork-registry-errors.spec.ts) |
| `fork_tool_guard.rs` | fork-tool-guard.ts | 3 (readonly-fork-tool-guard.spec.ts; the async teardown/inherited-owner cases are folded into simpler sync checks) |
| `shareable_catalog.rs` | shareable-catalog.ts | 3 (shareable-catalog.spec.ts minus the 3 cases that resolve installed packages) |
| `bundle_titles.rs` | bundle-titles.ts | 2 (bundle-titles.spec.ts, all cases) |
| `wire_json.rs` | wire-json.ts | 1 (wire-json.spec.ts) |
| `random.rs` | `randomBytes` | none |

Not yet ported from the specs:
- fork-registry-durability.spec.ts (6 cases)
- the operation cases of fork-registry-errors.spec.ts (201–281)
- the 3 package-resolution cases of shareable-catalog.spec.ts, which need `require.resolve.paths` from the package directory

Open design point: `fork_tool_guard::install_child_enforcement` is generic over a host context `C`, with the `ChildEnforcementPorts<C>` trait. It needs a review against the real host once the host exists.

## Liveshare originals not ported (host/*.ts, src line counts)

- owner-share-operations 986
- share-operations 136
- viewer-access-policy 557
- viewer-read 231
- viewer-fork 595
- viewer-lifecycle 576
- viewer-dispatch 809
- fork-enforcement 974
- share-host 714
- source-access 696
- tunnel-supervision 1058
- relay-authority 434
- owner-http-routes 372
- tunnel-worker
- share-remote
- relay-fetch
- relay-h2-idle
- source-sessions
- viewer-assets
- viewer-capability-selection / -types

Suggested order:
1. owner-share-operations validation, which is pure (ttl range, access summary, sessionTitle default).
2. viewer-access-policy.
3. fork-enforcement.
4. viewer flows.

Everything that is cordis, Typert Remote, HTTP or Relay socket glue is host integration. Report it as needs; do not invent a registry.

Client UI follow-ups (not runtime): the liveshare client `*.client.spec.tsx` surfaces, which are the share dialog, manage-shares, owner identity/login and share capabilities.

## Saved-format strings that can hold a lone surrogate (for the U+FFFD residual)

Since a5, owner-state, credential and fork-registry files are held: they are read with `js_json::parse` and written with `stringify_held_pretty`, so every field below keeps a lone unit as the original does. A lone unit in a share ID fails the load with "URI malformed", as `encodeURIComponent` does. Since a6, only the claim file (hostId and pid) is read plain, where a lone unit becomes U+FFFD; catalog manifests (`name`, `meta.title`) are held. `wire_json` (HTTP bodies) is held.

| file | field | can the original write a lone unit there? |
|---|---|---|
| owner-state.json | shareId, gatewayToken, instanceId | No: base64url of random bytes. |
| owner-state.json | relay, relayUrl, pendingRemovals[].relay | No: URL-normalized. |
| owner-state.json | createdAt, expiresAt | No: `toISOString`. |
| owner-state.json | sessionIds[] | Yes. `create` stores `request.sessionId` unvalidated (owner-share-operations.ts:371,415), if the Remote transport is JSON. |
| owner-state.json | sessionTitle | Yes, from the request (:375) and from a Session's own title (tunnel-supervision.ts:630). |
| owner-state.json | allowedSubjectIds[], access.*SubjectIds, access.selected.* | Yes: owner request strings, not checked for well-formedness. |
| owner-state.json | viewerPlugins[].plugin / endpoints | Unlikely: chosen from the catalog, but not re-validated on write. |
| owner-credential.json | displayName, subjectId, avatarUrl | Yes: they come from Relay JSON. |
| owner-credential.json | credential | No: a token. |
| forks.json | childSessionId, shareId, sourceSessionId | No: generated ids. |
| forks.json | creator.* | Yes: from the Relay-verified viewer principal (JSON). |
| forks.json | operations[].key, body | Yes: viewer-supplied. |
| owner-host.json | — | No: hostId and pid only. |

## Codex a4 fixes (check crate first, then the shared tree)

All a4 work was done in the check crate `/Volumes/Backup/dsh-rust-port-checks/expA-liveshare/runtime/` and copied to the shared tree only after it compiled and passed there (see "State at handoff").

- Host zone, Unix: a `TZ` that ICU does not know (a zone-file path, with or without `:`) becomes a fixed zone at the C library's standard offset, read with `localtime_r` as ICU's `uprv_timezone` does (`js_date::libc_standard_offset`). `host_zone_from` takes that offset as a parameter. The recording `record-host-zone.mjs` has 5 new path cases (29 in all). The test runs each case in a child of the test binary with `TZ` set.
- Host zone, Windows: an empty key name is recovered from the registry (`Time Zones` subkey whose `Std` equals the standard name, as `wintz.cpp` does). The user's territory (`GetUserGeoID` + `GetGeoInfoW(GEO_ISO2)`) row is tried before `001`. The table is the full CLDR `windowsZones` from ICU 79.1 data (142 keys). It is compile-checked for `x86_64-pc-windows-msvc`; there was no Windows run.
- Lone surrogates: held JSON is now its own type, `js_json::JsJson`, which has iterative `Drop` and `Clone`. Plain values use `parse_plain`, `stringify_plain` and `stringify_plain_pretty`, so their text is never decoded as held.
  - Frames (`tunnel_protocol`) and Timeline tool arguments and edit requests take `JsJson`.
  - `SessionEntry.data` is `JsJson`.
  - The liveshare file readers and writers use the plain functions.
  - `sha256_hex` hashes the bytes of the JSON text. `sha256_hex_held` (with U+FFFD) is used only for a raw request id.
  - Recorder: `timeline/tests/rust-port/record-marker-titles.spec.ts` (the U+FDD0 U+F0000, U+FFFD and lone U+D800 titles give three digests).
- Depth: `JSON.parse` has no nesting cutoff (null substitution removed). Timeline fails loudly with "Maximum call stack size exceeded" past `storage::STACK_DEPTH` (2,000) for appended records and checkpoint text.
- Projection replay: `SessionEntry {seq, time, kind, data, ignorable}`. `record_events` and `reopen` replay through `projection::apply` (turn/start, turn/end, tool/call, end-seed, inbox splice, plugin records).
- Should-fixes:
  - `1e400` is `Infinity`, held as the string `"\u{FDD0}Infinity"` (held text never has a marker before `I`). `stringify` writes it as `null`, `into_plain` reads it as `null`. zod `string` and `number` refuse it with zod's "received Infinity", the streamId logs `Infinity`, and the checkpoint metadata check reports `invalid_union` "Invalid input".
  - Checkpoint metadata drops `__proto__` at every level.
  - `owner_host_claim` release and unlink surface non-NotFound errors.
  - Share links encode the plain id, and a lone unit gives "URI malformed".
  - `wire_json::json` returns `Err` for 204/205/304 (TypeError) and <200/>599 (RangeError).
  - A failed continuation goes to `SessionHost::continuation_failed(cause)`.
  - `has_lone` no longer counts a written-out pair.

## Codex a5 fixes (same method)

- Unix host zone: `libc_standard_offset` now returns the C library's `timezone` after `tzset()`, which is ICU's `U_TIMEZONE`. Lord Howe stays +10:30. Two cases were added to `record-host-zone.mjs`: Lord_Howe and Kolkata paths (31 in all).
- Windows registry recovery:
  - It matches the `TZI` bias and both transition dates, as `wintz.cpp` does.
  - `HKEY_LOCAL_MACHINE` is sign-extended.
  - It is compile-checked for `x86_64-pc-windows-msvc`.
- Held text kept on load:
  - Owner state, the fork registry and the owner credential are read with `js_json::parse` (held) and written with `stringify_held_pretty`, so lone units are copied through.
  - The share link encodes `well_formed(id)`; a lone unit gives "URI malformed".
  - Plain reading remains only for the claim file and catalog manifests.
- No recursive drops:
  - The parser keeps every value in hand as `JsJson`, so trailing text or a syntax error after a deep value drops it iteratively.
  - The gateway frame stays `JsJson` until the status check.
  - `JsJson` and the new `PlainJson` (what `parse_plain` returns) compare with the iterative `deep_eq`.
- Should-fixes:
  - The checkpoint guard is applied to `metadata` only. Its schema is the only recursive one, so a deep unknown key reports "Unrecognized key", as Node does.
  - Checkpoint size is UTF-8 of the JavaScript text (`well_formed(text).len()`).
  - The tree id hashes the held `call_id` with `sha256_hex_held`.
  - The metadata check skips `__proto__` before validating.
  - Frame checks treat the held `Infinity` as a number (`js_str`).
  - `SessionHost::continuation_failed` has no default, and `CONTINUATION_FAILED` is the original's warning text.
  - The claim's staged-file removal error surfaces, as the original's `finally` does.
- The original's engine floor is Node 24.22.3 (`^24.22.3 || >=26.13.1`). `STACK_DEPTH` 2,000 approximates it: Node 24 overflows near 1,600 (append) and 1,850 (checkpoint), and Node 26 passes 2,000.

## Codex a6 fixes (same method)

- Class fix: after parsing, no raw `serde_json::Value` (or Map/Vec of it) is owned in liveshare, liveshare_protocol or timeline; owned JSON is `JsJson` (or `PlainJson`).
  - `SessionEvent<'a>::PluginRecord { kind: &str, data: &JsJson }` borrows the entry, so `record_events`/`reopen` never copy an ignored payload (projection.rs). Inherited records are copied with `deep_clone_map` into a `JsJson`.
  - `append` wraps `data` as `JsJson` first, so every early return drops it iteratively (storage.rs).
  - `Checkpoint.metadata: Option<JsJson>`; `without_proto` copies with `deep_clone_omitting(_, "__proto__")` and never visits a skipped subtree; `to_text` builds a `JsJson`.
  - `OwnerShare.access: Option<JsJson>`, `viewer_plugins: Option<Vec<JsJson>>`; `ForkRecord(JsJson)`, `ForkOperation.body: Option<JsJson>`; catalog/bundle `titles` and `descriptions: Option<JsJson>`, `ShareCapabilityGroup::to_value -> JsJson`; `SharedToolCall` args held, `rewrite -> JsJson` (`into_plain` for the host form); `ForkToolExecution.arguments` and `OwnerLoginSettlement::Ok.identity` are `JsJson`; tool `tasks` renaming uses `deep_clone`; `parse_relay_value -> Option<JsJson>`.
  - No shared type outside these directories forces a raw `Value` (nothing outside uses `SessionEvent`).
- Harness: `liveshare/deep_input_tests.rs` runs 100,000-level inputs on a 256 KiB thread for parse/parse_plain, append (overflow error, other-session refusal), record_events + reopen (unrelated plugin, inherited and live Timeline record with a deep unknown key), tool arguments, checkpoint from_string/from_json (overflow; array metadata "expected record, received array"; deep `__proto__` kept out; unknown key), owner state, fork registry, credential, gateway/relay frames, worker command and `read_json_body`. Checkpoint outcomes were recorded on Node 26.13.1 (probe deleted). It caught one recursive path in its own first draft (`json!` with a deep value), which is why inputs are assigned, not interpolated.
- Windows: `key_from_registry` matches `Std` (REG_SZ, ordinal, up to NUL) against `StandardName` before the TZI fields, and returns `None` on an enumeration error (js_date.rs). Compile-checked for `x86_64-pc-windows-msvc`.
- Held `Infinity`: `js_json::{js_str, is_js_string, js_number}`. Owner state, fork registry and credential readers use them, so `1e400` is no id, credential or name; a fork operation status `1e400` stays `Infinity` (written as `null`, as `JSON.stringify` does).
- Relay URLs: owner state passes `well_formed(held)` to `normalize_relay_url` (`held_relay_url`), so a literal U+FDD0 encodes once. `relay_url.rs` itself is unchanged (its callers pass plain text).
- Catalog: manifest `name` and `meta.title` are read held; the name compares as JavaScript strings (requested name held), titles keep lone units.
- Checkpoint: the depth guard is in `from_json` (so `from_string` and direct callers share it), counts only an object `metadata`, and skips `__proto__` subtrees; wrong-type metadata gives zod's "expected record".
- Claim reread compares decoded text (`read_claim -> Option<String>`, `from_utf8_lossy`).

## Integrate-ready (final, after Codex a9)

The coordinator closed review after a9. expA is ready to integrate. All files are already in the shared tree. Only the module declarations are missing.

### Module list for integration

Shared-tree confirmation (2026-12-12, after the fs worker restored read_tool/native.rs): `cargo check --lib --tests` EXIT 0, and `experimental::liveshare experimental::timeline` gives 79 passed, 0 failed. The 34-test gap to the check crate's 113 is the undeclared modules' tests plus the harness.

Add these to the shared `runtime/src/experimental/liveshare/mod.rs`. They are the lines the check crate's `mod.rs` has and the shared one lacks:

```rust
pub mod bundle_titles;
pub mod fork_registry;
pub mod fork_tool_guard;
pub mod owner_authorization;
pub mod owner_credential_file;
pub mod owner_host_claim;
pub mod owner_persistence;
pub mod owner_types;
pub mod random;
pub mod shareable_catalog;
pub mod wire_json;

#[cfg(test)]
mod deep_input_tests;
```

Keep the existing `#[cfg(test)] mod tests;`. Nothing else changes: `timeline/` and `liveshare_protocol/` are already declared and identical in both trees. Then run:

```
cargo test --offline --manifest-path runtime/Cargo.toml --lib -- experimental::liveshare experimental::timeline
```

Expect 113 tests: timeline 32, liveshare_protocol 38, liveshare 43.

### Known differences (all recorded; none is a blocker)

1. **V8 stack limits are modelled, not matched.** All figures are approximations measured on Node 26.13.1 on this Mac; the exact limit depends on the engine, flags and the stack in use.
   - `STRINGIFY_STACK_LEVELS` 5,611 (an element-keyed or 128-property object counts as 5,611 / 2,682 levels).
   - `JOIN_STACK_LEVELS` 4,435 (config `String(value)`).
   - `STACK_DEPTH` 1,550 (zod `z.json()` for request and checkpoint). A cold first call in a fresh process can overflow below 1,550. Node 24 (per Codex) gave about 1,600 for a request and 1,850 for a checkpoint.
2. **Compact stringify overflow is modelled for the measured V8 fast-path bailouts only.** These are:
   - an array-index key;
   - an own `get` or `toJSON` key;
   - 128 or more properties;
   - the first two-byte string being a key over an array.
   Other engine-internal bailouts are not modelled. Neither are repeated keys: V8 counts them toward 128, but the port sees only distinct keys. Pretty writes (owner state, fork registry) are always treated as recursive. The credential writer is not checked, because it is shallow.
3. **Overflow is reported as an error value, not a thrown `RangeError`.**
   - Config overflow is a pathless `ConfigIssue` with V8's message.
   - Writers and sends return `Err("RangeError: Maximum call stack size exceeded")` before the side effect.
4. **Held UTF-16 strings.**
   - Lone surrogates are kept through the held encoding at the JSON boundaries.
   - Timeline state fields and tool result texts are plain `String` by construction.
   - The claim file (hostId, pid) is read plain, so a lone unit there becomes U+FFFD. See the lone-surrogate table above for which saved fields can hold one.
5. **Checkpoint errors.** `json_metadata` reports `invalid_union` without zod's nested `errors` list.
6. **Test coverage gaps.** Codex's own minimal checkpoint for the marker digests is unknown; a recorded one is used. These are not ported:
   - fork-registry-durability.spec.ts (6 cases);
   - the operation cases of fork-registry-errors.spec.ts;
   - the 3 package-resolution cases of shareable-catalog.spec.ts;
   - the EPERM mock case of owner-host-claim.
7. **Open design point.** `fork_tool_guard::install_child_enforcement` is generic over a host context and needs review once the real host exists.
8. **Liveshare part 2 is not ported** (host plugin, gateway worker, HTTP routes, Relay sockets). See the originals list above. `packages/experimental/inspector` is out of scope.

### Windows checks for PC #3

The Windows host-zone code (`liveshare_protocol/js_date.rs`, `windows_host_zone` and `mod windows_zone`, plus `js_date_windows_zones.rs`) has only been compile-checked for `x86_64-pc-windows-msvc`. There has never been a Windows run. The Unix host-zone test is `#[cfg(unix)]`, so Windows has no automatic comparison. On PC #3 (no secrets, fake git identity, own windows only):

1. **Build and unit tests.** Run on native MSVC:
   ```
   cargo test --offline --manifest-path runtime/Cargo.toml --lib -- experimental::liveshare experimental::timeline
   ```
   Expect 113 minus the `#[cfg(unix)]` tests, with no failures. The `#[cfg(unix)]` tests cover file modes in owner_host_claim, owner_credential_file and owner_persistence, and the TZ child test in js_date. Also watch the `deep_input_tests` threads with a 256 KiB stack: Windows sets thread stacks differently, and they should still pass.
2. **Host zone against Node, per Windows zone.**
   - For each of these zones, set it with `tzutil /s "<name>"`: `W. Europe Standard Time`, `Pacific Standard Time`, `India Standard Time`, `Lord Howe Standard Time`, `UTC`, `Korea Standard Time`. Also try one with "Adjust for daylight saving time automatically" turned off.
   - In a fresh process for each zone, compare Node with the port:
     - Node: `node -e "console.log(Intl.DateTimeFormat().resolvedOptions().timeZone, Date.parse('2026-01-15T12:00:00'), Date.parse('2026-07-15T12:00:00'), Date.parse('Jan 15 2026 12:00'))"`
     - Port: `js_date::date_parse(..)` for the same texts, through a throwaway `#[test]` or example that prints `date_parse` results (do not commit it).
   - The numbers must match.
3. **Territory row.** With `Central Europe Standard Time`, switch the Windows region between Czechia and Hungary, then a region with no row of its own. The detected IANA ID must follow Node (territory row first, then `001`).
4. **`TZ` set on Windows.** Repeat step 2 with `TZ` set to `America/New_York`, `Invalid/Zone`, `UTC+3`, `EST5EDT`, an empty string, and unset. Use the values from `liveshare-protocol/tests/rust-port/record-host-zone.mjs`. Node-on-Windows TZ handling at startup is unverified, so record Node's actual results first, then compare.
5. **Registry fallback.** If a machine or zone has an empty `TimeZoneKeyName`, check that the `Std`-name match (the `Time Zones` subkey) picks the same key Node does. If no such zone can be set up, record it as not reproduced.

Report any mismatch as a js_date finding. These checks do not block integration.

## Codex a9 fixes (last round on this topic)

- Key-name bailouts are now a set, `STRINGIFY_SLOW_KEYS = ["get", "toJSON"]` (js_json.rs).
  - Probe on Node 26.13.1: `{key:null,"x":D}`, with D = 10,000 nested arrays.
  - Names tried: every own string key of the global object, of each global constructor and its prototype, of the Object, Array and Function prototypes, the iterator, generator, async-function and typed-array prototypes, `Reflect`, `JSON`, `Math`, `Atomics` and `Intl`; the descriptions of the well-known symbols; a list of descriptor and module words; and every name of one to three lowercase letters.
  - That is 1,084 + 18,306 names. Only `get` and `toJSON` threw, besides array indices.
  - `get` bails as a key at any position, as in an OpenAPI `paths[...].get`; `post`, `Get` and a `"get"` value do not. A `{"get":…}` chain costs an ordinary level (last pass 5,620).
- `STRINGIFY_ELEMENT_LEVELS` is lowered to 2,682 (Codex: literal 128-property members). The boundary tests move to `{"0"}` 2,682 / 2,683, pairs 1,814 / 1,815, and 128-property objects 2,682 / 2,683.
- Tests:
  - The `get` cases and their controls are in js_json and in the four-site "compact bailouts" harness.
  - The Timeline near miss now requires a successful append and one persisted entry.
- Anything else is the recorded known difference.

## Codex a8 fixes (same method)

- `stringify_overflows` (js_json.rs) now models every compact fast-path bailout measured on Node 26.13.1 (fresh `node` per run, `JSON.stringify(JSON.parse(text))`, binary search). Each one sends the whole call to the recursive path:
  - an array-index key;
  - an own `toJSON` key, whatever its value;
  - 128 or more properties: `k0..k126` plus `x` passes, 128 throws, and V8 counts repeated source keys;
  - the first two-byte string in output order (a unit above U+00FF, lone surrogates included) being a key whose value is an array: `{"Ā":[…]}` throws, while `{"Ā":{…}}`, `{"Ā":1}`, an earlier two-byte value and Latin-1 keys do not.
- Checked and not bailouts: `ToJSON`, a `"toJSON"` value, `__proto__`, escapes, `-0`, big numbers, `1e400`, long strings and wide arrays.
- On the recursive path, 128-property objects cost the same as element-keyed objects.
- Known difference: other engine-internal bailouts, and repeated keys (the port sees only distinct keys).
- Thresholds are the lowest measured last-passing depths, stated as approximations: pretty and slow-path arrays 5,611 (runs gave 5,611 to 5,623), element-keyed or 128-property objects 2,684 (2,684 to 2,689), pairs 1,815 (1,815 to 1,819), config `join` 4,435. The zod `STACK_DEPTH` stays 1,550, with a comment.
- Tests:
  - js_json `stringify_overflows_where_v8_measured` covers each condition at the model's boundary and its near misses. The non-boundary cases were re-run in Node, and all match.
  - deep_input_tests "compact bailouts" covers Codex's two counterexamples plus each condition at the tunnel send, the HTTP response, Timeline append and the host flush, with nothing sent or written. The near misses go through.

## Codex a7 fixes (same method)

- Raw deep owners: the inherited record's replaced `sessionId` (projection.rs), the copied `timeShare` replaced by `weight` (tools.rs), the presented-file rewrite's replaced values (shared_tools.rs) and the bundle catalog `Vec<Value>` (bundle_titles.rs) are all dropped with `js_json::dispose`. `saved_period` reads with `js_json::parse` (periods.rs). Config's `String(value)` is iterative and returns V8's overflow past 4,435 nested arrays (a8; was 4,437), the `join` limit measured on Node 26.13.1 (config.rs `JOIN_STACK_LEVELS`; reported as a pathless `ConfigIssue`, where the original throws a `RangeError`).
- Left as they are: writer temporaries that are built and moved into a `JsJson` with no early return between, and the helpers that return owned trees by design (`into_held`, `PlainJson::into_value`, `deep_clone`); their callers wrap or dispose.
- Deep writes fail where Node fails, before the side effect: `js_json::stringify_overflows(value, pretty)` is used by the owner-state writer, the fork-registry commit, `send_frame`, `wire_json::json` and Timeline `append`, and the harness host's flush (as row.ts).
  - Measured on Node 26.13.1, fresh `node -e`, `JSON.stringify(JSON.parse(text))`: pretty passes 5,619 levels (5,416 in vitest, 16,382 in a worker). **Compact passed 300,000 levels**: V8's fast path is iterative. It falls back to the recursive path only when an object has an array-index key; then the limit is 5,619 levels, an element-keyed object costs about 2.09 levels, and 2,688 `{"0":…}` levels or 1,818 `[{"0":…}]` pairs pass. (a8 replaced these with the lowest measured figures; see above.) So at the harness depth a compact send or HTTP body of plain nesting succeeds, as Node does, and an element-keyed nest fails. This differs from the review's statement that compact stringify throws at that depth.
  - Timeline `append` checks the compact stringify before the 2 MiB tree limit, then the zod `z.json()` depth for `plugin:timeline/request` only. The other record schemas strip unknown keys unvisited.
  - `STACK_DEPTH` (zod `z.json()`, request and checkpoint) is now 1,550. Measured with Node 26.13.1 and tsx: warm 1,562 (`fromString`), 1,771–1,776 (`fromJson`), 1,875 (request); cold first call about 1,310–1,340 and 1,250–1,275; vitest 2,000. All of these are approximations.
- Harness (`deep_input_tests.rs`):
  - It uses a valid tree record with a deep extra key, live and inherited (deep `sessionId`).
  - The flush emulates the SQLite writer.
  - It asserts the exact `__proto__` output and full depth.
  - Writes refuse with the file and directory untouched.
  - It covers frame send and HTTP (plain vs element-keyed), unsupported-frame refusal, credential-token decoding, the presented-file rewrite, the bundle catalog, deep config, and `weight` over a deep `timeShare`.
- Integration: `#[cfg(test)] mod deep_input_tests;` goes with the 11-module list (not in the shared `mod.rs` now).

## State at handoff (shared tree)

- The a7 (15), a8 (4) and a9 (2) files were copied to the shared tree after the check crate built and passed. The shared tree's experimental/ now matches the check crate, except `liveshare/mod.rs`.
- Check crate (`ported_runtime-7723501884133dec`): 113 passed, 0 failed (`experimental::liveshare experimental::timeline`): timeline 32, liveshare_protocol 38, liveshare 43. No warnings in these directories.
- Shared-file edits: none outside my directories (`Cargo.toml` untouched).
- Public API other workers see:
  - `liveshare_protocol::JsJson`
  - `js_json::{parse -> JsJson, parse_plain -> PlainJson, stringify(&JsJson), stringify_plain(_pretty), stringify_held(_pretty), depth, depth_omitting, deep_clone_omitting, deep_eq, infinity, js_str, is_js_string, js_number, stringify_overflows, STRINGIFY_STACK_LEVELS, STACK_OVERFLOW}`; `send_frame -> Result`, `owner_state_document -> Result`
  - `timeline::storage::{SessionEntry, STACK_DEPTH, CONTINUATION_FAILED}`; `projection::SessionEvent<'a>` (borrows)
  - `SessionHost::{flush(&[SessionEntry]), followup -> Vec<SessionEntry>, now, continuation_failed (required)}`
  - `execute_*` and `parse_edit_request` take `&JsJson`; `SharedToolCall::rewrite -> JsJson`.
- Removed: `js_json::{MAX_DEPTH, parse_checked, top_level_members}`.

## Residuals to keep in view

- Windows host zone:
  - Only compile-checked for `x86_64-pc-windows-msvc`; there was no Windows run.
  - Node-on-Windows TZ handling at startup is unverified.
- Strings keep UTF-16 through a held-`String` encoding (`liveshare_protocol/js_string.rs`), now typed at the JSON boundaries (`JsJson`).
  - Inside Timeline's state, held text is still a plain `String` field by construction.
  - Tool result texts built from task fields are returned as `String` without a plain/held type.
  - Readers must use `js_json::js_str` (not `as_str`) on held values; the liveshare file readers and frame checks do.
- Depth: V8's stack limit is not matched exactly (engine floor Node 24.22.3; Node 24 per Codex: about 1,600 for a request and 1,850 for a checkpoint). Since a7 the port throws above `STACK_DEPTH` = 1,550, measured on Node 26.13.1 (see storage.rs).
- V8 stack limits are modelled, not matched: `STRINGIFY_STACK_LEVELS` (5,611; element-keyed or 128-property objects 2,682), `STACK_DEPTH` (1,550, zod `z.json()`), `JOIN_STACK_LEVELS` (4,435). All are approximations measured on Node 26.13.1 on this Mac. Compact stringify overflow is modelled for the measured V8 fast-path bailouts only. The credential writer is not checked, because it is shallow.
- `json_metadata` pushes `invalid_union` without zod's nested `errors` list; only the first issue's path and message reach the checkpoint error.
- Codex's own minimal checkpoint for the marker digests (prefixes ac46d5af756904a8 / db851db5cdcd4ce0) is not known. The test uses its own recorded checkpoint (record-marker-titles.spec.ts) and checks three distinct digests.
- Checks-copy recorders added or changed:
  - timeline/tests/rust-port/record-core.spec.ts
  - timeline/tests/rust-port/record-json-errors.mjs
  - timeline/tests/rust-port/record-lone-history.spec.ts
  - timeline/tests/rust-port/record-marker-titles.spec.ts (new)
  - liveshare-protocol/tests/rust-port/record-host-zone.mjs (5 path cases added)
  - The scratch probe probe-limits.spec.ts was deleted.

## Liveshare part 2, first slice (replacement worker, 2026-12-12)

Part 1 re-confirmed against the spine of 2026-12-12 (check crate re-synced from the shared tree, own `liveshare/mod.rs` kept): `experimental::liveshare experimental::timeline` 113 passed. Nothing in liveshare, liveshare_protocol or timeline uses `ToolOutcome`, `Agent::dispose` or `dispose_agent`.

New modules (check crate first, then shared tree):

| module | original | verification |
|---|---|---|
| `pending_rpc.rs` | owner-gateway/pending-rpc.ts | 4 tests = gateway-pending-rpc.spec.ts, every case |
| `gateway_worker.rs` (+ `gateway_worker_tests.rs`, `test_frames/gateway_worker.json`) | owner-gateway/worker.ts | recorder `liveshare/tests/rust-port/record-gateway-worker.spec.ts` (checks copy) runs 33 scenarios against the real `runGatewayWorker()` with the spec's `ws` double; the Rust test replays every step and compares IPC events (request tokens named by order), console lines, exits, socket counts, and per-socket URL, headers, sent frames, pings, terminated, readyState. Scenarios cover every case of gateway-worker.spec.ts, the replay cases of gateway-access-state-replay.spec.ts, two shares, lone surrogates and a held `Infinity` id |
| `owner_http_routes.rs` (+ `owner_http_routes_tests.rs`) | host/owner-http-routes.ts | 12 tokio tests: every case of owner-http-routes-unit.spec.ts plus malformed bodies, 409/403 paths, unknown state/origin |

Design: the worker is the original's state machine without I/O. The driver feeds IPC commands, socket events (`on_open/on_message/on_close/on_error/on_unexpected_response/on_pong`) and time (`advance_to`), and the worker acts through `GatewayIo` (dial, send, ping, close/terminate returning a synchronous close event or `None`, notify, log, warn). Timers fire in Node order (due, then creation id; an interval keeps its id). Uncaught throws of the original (unbuildable registration URL, frame too deep to stringify) are returned as `Err(String)`: the process would die. The routes take a host trait `OwnerRouteHost` (operation capture, credential store, tunnel passes, Relay transport) and are dispatched by `OwnerHttpRoutes::handle(path, origin, body)`; code collections run as `tokio::spawn` tasks shared through a `watch` channel, as the original shares the promise.

Still not ported: share-host, share-remote, owner-share-operations, share-operations, viewer-access-policy, viewer-read/fork/lifecycle/dispatch, fork-enforcement, source-access, tunnel-supervision, tunnel-worker (host side), relay-authority, relay-fetch, relay-h2-idle, viewer-assets, viewer-capability-selection, source-sessions, and the real Relay socket driver for `GatewayIo`.

Relay socket driver plan (no new crate needed): `reqwest` 0.13.5 (already a dependency) has `Response::upgrade()` (ungated in async_impl/upgrade.rs), giving an `AsyncRead + AsyncWrite` stream over its rustls TLS. A client needs: ws→http scheme mapping, `Upgrade`/`Sec-WebSocket-Key`/`Version` headers, 101 check (other status → `on_unexpected_response`), masked client frames (inspector/ws.rs reads unmasked server frames with `require_mask = false` but only writes server frames), ping/pong, close handshake. To match `ws`, terminating a CONNECTING socket must deliver `error` "WebSocket was closed before the connection was established" and then `close` 1006 on a later tick (the recorded `deferClose` scenario is that sequence). Verify against a local Node `ws` WebSocketServer.

## Grok a10 fixes (2026-12-12)

- BLOCKER, heartbeat after a stalled loop: `gateway_worker.rs` timers now follow Node's timer lists (`lib/internal/timers.js` `processTimers`/`listOnTimeout`): one list per duration in insertion order, lists ordered by (expiry, list id); at a wake-up each due timer runs once with the clock at the wake-up; an interval is re-inserted from the time its callback started, unless the callback cleared it. Recorder with REAL Node timers: `liveshare/tests/rust-port/record-gateway-stall.spec.ts` (80 s stall inside a callback, snapshots at +0/+5/+30/+55 s, ~2.5 min) → `test_frames/gateway_stall.json`; test `a_stalled_loop_runs_the_heartbeat_once_and_restarts_its_period`. Node: one ping at the wake-up, miss at wake+25 s, terminate at wake+50 s. The 33 fake-timer scenarios still replay unchanged. Two "refused one owner command" lines in that recording come from vitest's own worker IPC; the test filters them.
- SHOULD-FIX, Relay request deadline: `RelayPost` now carries `content_type` ("application/json") and `timeout_ms` (10,000), and the routes wrap every Relay request in `tokio::time::timeout` (an expired request is the aborted fetch's rejection: the poll leaves the transaction awaiting its code, the exchange settles `owner-login-failed`). Test `abandons_a_relay_that_never_answers_at_the_deadline_and_keeps_the_transaction_waiting` (deadline set to 50 ms with `with_relay_timeout_ms`).
- NIT, console held text: `viewer_request_fields` (liveshare_protocol/tunnel_protocol.rs) returns `op` held, unchanged, as the original; the gateway replay compares console lines as held text (lone `\udc00` locked).
- NIT, duplicate pending id: `handle_gateway_frame` returns `Result`; the impossible duplicate is an `Err` (uncaught), not a panic.
- Thread policy: code collections use `tokio::task::spawn_local` (callers inside a `LocalSet`); `OwnerRouteHost` and `HostFuture` dropped their `Send + Sync`/`Send` bounds.
- Mutations (caught 4/4): burst interval re-insert (stall test), timeout removed (deadline test hangs; killed by a 90 s perl alarm), content type changed (collects test), `op` well-formed again (replay console).

## Relay socket and live gateway driver (2026-12-12)

- `relay_socket.rs`: the `ws` 8.21.3 client behaviour the worker uses, over `reqwest` 0.13.5's HTTP/1.1 `Response::upgrade()` (no new crate). Local task per socket (`spawn_local`), events through a sink. Handshake (`Sec-WebSocket-Key/Version`, `Upgrade`, `Accept` and `Upgrade` checks, no redirects, no proxy), `unexpected-response` then `error("WebSocket was closed before the connection was established")` + `close(1006)` on the worker's terminate, masked client frames, fragment reassembly, UTF-8 check, auto-pong while open, close echo (1005 for an empty close), data after a close ignored, `ws`'s receiver error messages and statuses (error, close frame with the status, `close(1006)`), 30 s close timeout, `maxPayload` 100 MiB.
  - Recorder `liveshare/tests/rust-port/record-relay-socket.mjs` (plain node, run from the liveshare package dir): 18 scripted raw-TCP server scenarios against the real `ws` client → `test_frames/relay_socket.json`. `relay_socket_tests.rs` runs the same scripts on a tokio listener and compares client events, the frames the server received (opcode, FIN, mask, payload) and the request line/headers.
  - Known differences: no `permessage-deflate` offer; transport errors use `ws`/Node wording only for ECONNREFUSED/ECONNRESET/ETIMEDOUT/ENOTFOUND (target is host:port from the URL, not the resolved address).
  - Uses `tokio::net` in tests only (enabled through reqwest's tokio features, not listed in runtime/Cargo.toml; integrator may add `"net"` explicitly).
- `gateway_driver.rs`: `run_gateway(input, output, client, clock)` — the worker process as a local future: `GatewayInput::{Command, Disconnect}` in, `GatewayOutput::{Event, Log, Warn, Exit, Crash}` out; `advance_to(clock.now())` before each command, socket event and timer wake-up (`next_due()`); closed sockets are forgotten; frames go out well-formed (UTF-8). Tests against a raw local Relay: a 401 refusal (two `share-error`s, the second `reconnectStopped`, and the two warnings), and a request round trip plus shutdown (close frame 1000 "share removed", `Exit(0)`).

## Tunnel worker supervisor (2026-12-12)

- `tunnel_worker.rs`: port of `src/host/tunnel-worker.ts` (`TunnelWorker`) as a state machine over `TunnelChildIo` (spawn, send, connected, exited, kill, emit, warn, new_token): lazy start, queue until `ready`, registrations with fresh tokens, request/answer and cancel correlation, committed access state applied to the replayed spec, worker exit → `share-error` per registration and restart with backoff (cap 10 s, reset after 30 s alive), replay of current registrations (queued adds dropped), `stop()` (shutdown, SIGTERM 1 s, SIGKILL 2 s; settles on exit).
  - Recorder `liveshare/tests/rust-port/record-tunnel-worker.spec.ts` (fake child + fake timers; `randomUUID` counted via `vi.mock('node:crypto')`; run with TMPDIR under the check crate, the original creates a log folder per start) → `test_frames/tunnel_worker.json`, 24 scenarios covering the supervisor spec, the restart spec's replay/intent cases and the lifecycle spec's request cancellation. The replay compares emitted events, warnings, settled stops, per-child sent messages and signals.
- `tunnel_child.rs`: `run_tunnel_worker(input, listener, warn, client, clock)` — the live supervisor with each child a `run_gateway` task (spawn → `spawn` event, gateway `Event` → message, `Exit(code)` → exit, `Crash` → exit code 1 with the error in the log, kill → task dropped and `exit(null, signal)`); child log lines go to `liveshare-worker-XXXXXX/tunnel.log` (0600) under the system temp folder per start. `TunnelHostInput::{Send, Start, Stop(done)}`; dropping the sender stops it. Tests against a raw local Relay: publish + stop, and a 403 refusal through the supervisor.
- Not ported (in-process worker): `workerTransportEnv`/`workerNodeModeEnv`, `gatewayWorkerCommand` (spec gateway-command.spec.ts), the transport/Node-mode env cases of tunnel-worker.spec.ts.

## Grok a12 fold-in (2026-12-12)

- SHOULD-FIX fragments: `MAX_FRAGMENTS` 16,384 data frames per message; the next one is `Too many message fragments` (no prefix), close status 1008, then `close(1006)` (receiver.js:504). Recorded scenarios "too many fragments" (16,385) and "many fragments under the cap" (16,384).
- SHOULD-FIX event order: socket events carry the time they happened; the driver runs `advance_to(event time)` before delivering one, so only timers due by then run first (Node's poll-phase order), and `ready_state` reports CONNECTING until the worker has handled `open` (`ws` sets OPEN and emits `open` in one tick). No deterministic test (the timers involved are 25 s and 1 h); covered by review.
- NIT half-close: after a protocol error the close frame is followed by a write shutdown (`receiver._writableState.errorEmitted` in `close()`); recorded scenario "protocol error half-closes" (the server sees the client's FIN before its own end).
- NIT throws: `send`/`ping` return `Err("Error: WebSocket is not open: readyState 0 (CONNECTING)")` while connecting; `close` while open returns `TypeError: First argument must be a valid error code number` / `RangeError: The message must not be greater than 123 bytes` and leaves the socket CLOSING with no frame (websocket.js:320, sender.js:190/198). Test `refuses_what_ws_throws_for`. Recorded "ping while closing is not answered".
- NIT clock: documented as a known difference on `Clock` (one monotonic clock for timers and `Date.now()` reads).

## Plan for tunnel-supervision (next worker)

`src/host/tunnel-supervision.ts` (1,058 lines) sits on `run_tunnel_worker` (`TunnelHostInput::Send`, events to `settle`). Its `deps`: `ownerShares` (Map<string, OwnerShare>, mutated: `online`, `reconnectStopped`, `sessionTitle`), `pendingRemovals`, `instanceId`, `allowedSubjectIds`, `ownerContext`, `ownerIdentity`, `relay: RelayAuthority` (applyRelayAccess / forgetRelayAccess / invalidateRelayAccess …, relay-authority.ts 434), `viewerRead()` (`answer(shareId, request, actor, signal)` → {status, body}; viewer-read.ts 231), `accessChanged`, `cancelShareTurn`, `reconcileSourceAccess`, `cancelChildTurns`, `disposed`, `ownerCredentialFile`, `storedCredential`/`setStoredCredential`, `persistOwnerState`, `ctx` (session titles for `reconcileShareTitles`), `relayFetch`. Functions: settle (event routing; viewer requests forwarded with an abort per token; 400 for an unparsable request via `parseViewerRequest` in viewer-channel.ts; 500 `viewer-read-failed`), send, waitForShare (timer → `gateway-timeout`), share expiry timers (capped at 2^31−1), deleteRelayRow / flushPendingRemovals / armPendingRemovalRetry (30 s, max 30 min), reconcileShareTitles, shareSpec / ownerIdentityRow / readerFacingOwnerName, reregisterOfflineShares, relay facts (credential support, claim), credentialForRelay / claimableCredentialForRelay / registrableCredentialForRelay / adoptReportedCredentialHorizon, probeRelayCredentialSupport, claimOwnedShares, ownerIdentityStatus, httpReachable / probeRelayConnectivity / registrationCheck / probeRelayPublish, dispose. Specs: tunnel-supervision-unit.spec.ts (+ tunnel-supervision-fake-worker.ts), host-relay-checks, host-relay-override, relay-authority-unit, relay-authority-management.host, viewer-read-refusal, viewer-reader-peer. Suggested: put RelayAuthority, ViewerReadService and the session-title lookup behind traits, the timers on the same wake-time model, and record the unit spec's scenarios with its fake worker as the earlier slices did.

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

### State at stop (2026-12-13, move to the new PC)

- Check crate (synced from shared 2026-12-12 ~23:50, own `liveshare/mod.rs` kept): `cargo-q.sh test --offline --manifest-path runtime/Cargo.toml --lib -- experimental::liveshare experimental::timeline` → 187 passed, 0 failed (final6.log). No mutation applied; every mutated file was restored and cmp'd against `snap-backup/mutA/`.
- Mutations (caught 12/12): reconnect marker set on any share-error; backoff ×3; aborted viewer answer still sent; expiry using the armed session ids; empty owner credential header sent; create keeps a failed registration; reconnect merges ACL back; stop skips the second persist; derived plugin access for older records; capability endpoint sort; driver advancing to `now` instead of the event time (paused-clock test); `ttlMinutes: null` read as invalid in updatePermissions. (A first try at the marker mutation was equivalent and survived; the replacement was caught.)
- Shared tree: all eleven files above are copied (identical to the check crate). Shared `liveshare/mod.rs` does NOT yet declare the six new modules, so only the `gateway_driver.rs`/`gateway_driver_tests.rs` changes compile there now; `cargo-q.sh check --offline --manifest-path runtime/Cargo.toml --lib --tests` on shared → exit 0 (shared-check6.log).
- Only in expA-liveshare: its `liveshare/mod.rs` (with the six lines), `snap-backup/`, logs, the recording `rec/tunnel_supervision.json` (same as `test_frames/`). The recorder is in the checks copy of the original: `original-841f76d/packages/experimental/liveshare/tests/rust-port/record-tunnel-supervision.spec.ts` (run from the checks-copy root: `OUT_DIR=… TMPDIR=… node_modules/.bin/vitest run <that file>`, about 15 s, three real 5 s AbortSignal timeouts).

### Next steps

1. Integrator: add the six `pub mod` lines (owner_share_operations, relay_fetch, share_remote, tunnel_supervision, viewer_capability_selection, viewer_channel) to shared `liveshare/mod.rs`, run the shared liveshare tests (expect +~51 tests), and send the slice for review (with the a13 findings on the tunnel worker, not yet received here).
2. Port relay-authority.ts (434) behind the `RelayAuthority` + `OwnerRelayAuthority` traits (specs relay-authority-unit, relay-authority-management.host), then viewer-read.ts (231) behind `ViewerReadService` + `ShareViewerRead` (viewer-read-refusal, viewer-reader-peer).
3. Host-side specs not yet ported for the supervision: host-relay-checks.spec.ts, host-relay-override.spec.ts (they need the share host).
4. Share host (share-host.ts, 714) once the plugin_host needs above exist; then source-access, fork-enforcement, viewer flows.
