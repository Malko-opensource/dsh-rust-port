#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
M=$DSH_FACTORY/dsh-rust-port-checks/core-session-host/mutate.sh
O=../overrides/runtime/src
sh $M ${O}/live_agents.rs 's/sessions\.close_writer\(session\)\.await/sessions.dispose(session).await/' plugins::session_host
sh $M ${O}/sqlite_sessions/live.rs 's/state\.closed_logs\.insert\(id\.clone\(\), \(writer\.clone\(\), events, inherited\)\);/let _ = (events, inherited);/' plugins::session_host
sh $M control.rs 's/\.take\(first_queued\.unwrap_or\(usize::MAX\)\)/.take(usize::MAX)/' plugins::session_host
echo MUTANTS-DONE
