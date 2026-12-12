#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation batch after the ask-26 switch-over: each mutant undoes one fix;
# its reproducing test must fail. (mutants3: the five mutants it ran cleanly
# before the shared-tree change are recorded in mutants3-result.txt.)
M=$DSH_FACTORY/dsh-rust-port-checks/core-session-host/mutate.sh
O=../overrides/runtime/src
sh $M control.rs 's/self\.only\.as_ref\(\)\.is_some_and\(\|only\| only != signal\.session_id\(\)\)/false/' plugins::session_host
sh $M search.rs 's/flag\.load\(Ordering::Acquire\)/false/' plugins::session_host
sh $M ${O}/sqlite_sessions.rs 's/\.filter\(\|\(_, entry\)\| entry\.is_some\(\)\)/.filter(|_| false)/' plugins::session_host
sh $M commands.rs 's/if error == held \{/if false {/' plugins::session_host
sh $M ${O}/projection_native.rs 's/messages\(claim\.get\("pending"\)\)\?;//' projection_cache
sh $M ${O}/projection_fold.rs 's/match native_reader\(&self\.units, &input\) \{/match true {/' plugins::session_host
sh $M ${O}/projection_fold.rs 's/\.enumerate\(\)\.take\(live\)/.enumerate()/' plugins::session_host
sh $M ${O}/projection_fold.rs 's/Err\(failure\) => \{\n(\s+)cursor\.frozen_from = Some\(index\);/Err(failure) => {\n$1cursor.frozen_from = None;/' plugins::session_host
sh $M ${O}/session_events.rs 's/if session_seq == 0 \{ -1 \} else \{ session_seq as i64 - 1 \}/session_seq as i64/' session_events
sh $M ${O}/session_events.rs 's/wire\["startedAfterSeq"\] = durable_cursor\.into\(\);//' session_events
sh $M ${O}/sqlite_sessions/live.rs 's/if Arc::ptr_eq\(current, &signals\) \{/if true {/' plugins::session_host
sh $M agent_events.rs 's/agent\.snapshot_events\(0, None\)\.len\(\) as u64/0/' plugins::session_host
sh $M agent_events.rs 's/move \|agent: &AgentRef\| signals\.publish\(SessionSignal::AgentDisposed \{ id: session_id\(agent\) \}\)/move |agent: \&AgentRef| { let _ = (\&signals, agent); }/' plugins::session_host
echo MUTANTS-DONE
