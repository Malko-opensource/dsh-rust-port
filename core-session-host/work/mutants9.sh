#!/bin/sh
# Mutation batch for the sesshost4 should-fixes and ask 25 (2026-12-13, new Mac).
M=$(dirname "$0")/../mutate.sh
L=plugins::session_host::live_tests
sh $M overrides/runtime/src/sqlite_sessions/live.rs 's/Some\(log\) => Ok\(read\(&log\)\)/Some(_) => Err(String::new())/' $L::a_closed
sh $M overrides/runtime/src/sqlite_sessions/live.rs 's/state\.closed_logs\.insert\(id\.clone\(\), \(writer\.clone\(\), Arc::new\(log\)\)\);/drop(log);/' $L::a_closed
sh $M mod.rs 's/let observed = live\.observe_bound\(&writer, \|snapshot\| \{/let observed = writer.observe(|snapshot| {/' $L::a_closed_but_bound
sh $M list.rs 's/live\.observe_bound\(&writer, \|snapshot\| self\.live_summary\(&header, snapshot, &agents\)\)\n            \.ok\(\)/writer.observe(|snapshot| self.live_summary(&header, snapshot, &agents)).ok()/' $L::a_closed_but_bound
sh $M control.rs 's/let Ok\(folded\) = live\.observe_bound\(&writer, /let Ok(folded) = writer.observe(/' $L::a_closed_but_bound
sh $M overrides/runtime/src/session_events.rs 's/if queued == id => return QueuedFold::Skip,/if queued == id => {}/' queued_fold $L::observe_projections_skips
sh $M control.rs 's/Some\(QueuedFold::Skip\) => return None,/Some(QueuedFold::Skip) => usize::MAX,/' $L::observe_projections_skips
sh $M control.rs 's/self\.resync\(&id, error\);/drop(error);/' $L::a_framing_error
sh $M control.rs 's/changes: baseline\.values\.iter\(\)/changes: baseline.values.iter().take(1)/' $L::a_framing_error
sh $M control.rs 's/self\.cursors\.insert\(id\.clone\(\), cursor\);\n                self\.pending/drop(cursor);\n                self.pending/' $L::a_framing_error
sh $M overrides/runtime/src/projection_native.rs 's/self\.definition\.try_apply\(state, event\)\?;/let _ = self.definition.try_apply(state, event);/' inbox_tests
sh $M overrides/runtime/src/projection_native.rs 's/next\.apply\(name, &fields, seq\)\?;\n            state\.inbox = next;/let _ = next.apply(name, &fields, seq);\n            state.inbox = next;/' inbox_tests
