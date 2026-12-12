#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Apply (or with "restore", undo) one batch of independent mutations for the
# mcp1 fixes, each aimed at one new test. Originals are kept under orig/.
set -e
S=$DSH_FACTORY/dsh-rust-port-checks/core-mcp/runtime/src/plugins
O=$DSH_FACTORY/dsh-rust-port-checks/core-mcp/mutate2/orig
FILES="mcp/client/mod.rs mcp/wire/client.rs mcp/wire/stdio.rs credentials/local.rs mcp/client/status.rs mcp/client/schema_check.rs mcp/wire/http.rs mcp/wire/shape.rs mcp/client/generation.rs"
if [ "$1" = restore ]; then
  for f in $FILES; do cp "$O/$(echo $f | tr / _)" "$S/$f"; done
  for f in $FILES; do cmp "$O/$(echo $f | tr / _)" "$S/$f"; done; echo restored; exit 0
fi
mkdir -p $O; for f in $FILES; do cp "$S/$f" "$O/$(echo $f | tr / _)"; done
# A: the instance disposer settles the whole root (unloading_a_server_row_does_not_wait_on_itself).
perl -0pi -e 's/instance\.fiber\.stop_and_settle\(&self\.owner\)\.await;/instance.fiber.stop(&self.owner);\n        self.owner.root().settle().await;/' $S/mcp/client/mod.rs
# B: a text id is truncated to an integer (text_ids_match_only_their_number_and_overflow_closes).
perl -0pi -e 's/\.filter\(\|f\| f\.is_finite\(\) && f\.fract\(\) == 0\.0 && f\.abs\(\) <= 9_007_199_254_740_991\.0\)/.filter(|f| f.is_finite())/' $S/mcp/wire/client.rs
# C: a framing overflow keeps the session (same test).
perl -0pi -e 's/super::runtime::spawn\(transport\.close\(\)\);/let _ = transport;/' $S/mcp/wire/stdio.rs
# D: block strings always clip (newline_and_control_values_render_as_recorded).
perl -0pi -e 's/Some\(position\) if value == end \|\| position != end\.len\(\) - 1 => "\+",/Some(position) if value == end || position == usize::MAX => "+",/' $S/credentials/local.rs
# E: the watcher ignores content (same_size_edits_publish_and_close_is_prompt).
perl -0pi -e 's/bytes\.hash\(&mut hasher\);/let _ = &bytes;/' $S/credentials/local.rs
# F: a scoped handler admits every agent (scoped_handlers_refuse_other_agents).
perl -0pi -e 's/Allowed::Agent\(owner\) => owner == agent,/Allowed::Agent(owner) => { let _ = (owner, agent); true }/' $S/mcp/client/status.rs
# G: unsupported keywords pass (output_schemas_outside_the_subset_are_refused).
perl -0pi -e 's/    "unevaluatedProperties",\n//' $S/mcp/client/schema_check.rs
# H: the SSE id survives a dispatch (sse_events_dispatch_as_eventsource_parser_does).
perl -0pi -e 's/id: self\.id\.take\(\),/id: self.id.clone(),/' $S/mcp/wire/http.rs
# I: an input schema needs no type (results_are_checked_against_their_method_shapes).
perl -0pi -e 's/Some\(schema\) => schema_object\(schema, &at\(path, "inputSchema"\), modern, true\)\?,/Some(schema) => object(schema, path).map(|_| ())?,/' $S/mcp/wire/shape.rs
# J: modern HTTP cancels by notification (modern_http_cancellation_aborts_the_request_stream).
perl -0pi -e 's/let request_abort = \(modern && transport\.per_request_stream\(\)\)\.then\(AbortSignal::new\);/let request_abort: Option<AbortSignal> = None;/' $S/mcp/wire/client.rs
# K: OAuth reaches the HTTP factory (oauth_is_refused_by_every_entry_point).
perl -0pi -e 's/TransportConfig::Http \{ oauth: Some\(_\), \.\. \} => Err/TransportConfig::Http { oauth: Some(_), .. } if false => Err/' $S/mcp/client/generation.rs
for f in $FILES; do cmp -s "$S/$f" "$O/$(echo $f | tr / _)" && echo "UNCHANGED $f"; done; echo applied
