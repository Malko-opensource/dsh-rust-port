#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation batch for the Codex sesshost1 fixes: each mutant undoes one fix;
# the reproducing test for it must fail.
M=$DSH_FACTORY/dsh-rust-port-checks/core-session-host/mutate.sh
O=../overrides/runtime/src
sh $M ${O}/sqlite_sessions/buffer.rs 's/\.skip\(before\)/.skip(0)/' plugins::session_host session_events
sh $M follow.rs 's/self\.assistant && ordinal > self\.cut/self.assistant/' plugins::session_host
sh $M mod.rs 's/if attached\.is_some_and\(\|writer\| !closed/if false \&\& attached.is_some_and(|writer| !closed/' plugins::session_host
sh $M subagent.rs 's/\.filter\(\|registry\| registry\.has\("subagent"\)\)/.filter(|_| true)/' plugins::session_host
sh $M control.rs 's/self\.only\.as_ref\(\)\.is_some_and\(\|only\| only != signal\.session_id\(\)\)/false/' plugins::session_host
sh $M session_query/mod.rs 's/if !same_listing\(&before, &after\) \{/if false {/' plugins::session_host
sh $M session_query/mod.rs 's/compatible\(&header, durable\)\?;/let _ = compatible(\&header, durable);/' plugins::session_host
sh $M session_query/mod.rs 's/values\.sort\(\);\n(\s+)values\n/values\n/' plugins::session_host
sh $M search.rs 's/flag\.load\(Ordering::Acquire\)/false/' plugins::session_host
sh $M ${O}/sqlite_sessions.rs 's/\.filter\(\|\(_, entry\)\| entry\.is_some\(\)\)/.filter(|_| false)/' plugins::session_host
sh $M commands.rs 's/if error == held \{/if false {/' plugins::session_host
sh $M ${O}/projection_native.rs 's/messages\(claim\.get\("pending"\)\)\?;//' projection_cache
sh $M ${O}/projection_fold.rs 's/match native_reader\(&self\.units, &input\) \{/match true {/' plugins::session_host
sh $M ${O}/projection_fold.rs 's/\.enumerate\(\)\.take\(live\)/.enumerate()/' plugins::session_host
sh $M ${O}/projection_fold.rs 's/Err\(failure\) => \{\n(\s+)cursor\.frozen_from = Some\(index\);/Err(failure) => {\n$1cursor.frozen_from = None;/' plugins::session_host
sh $M ${O}/session_events.rs 's/if session_seq == 0 \{ -1 \} else \{ session_seq as i64 - 1 \}/session_seq as i64/' session_events
sh $M ${O}/session_events.rs 's/wire\["startedAfterSeq"\] = durable_cursor\.into\(\);//' session_events
echo MUTANTS-DONE
