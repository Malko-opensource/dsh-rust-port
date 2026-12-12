#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
M=$DSH_FACTORY/dsh-rust-port-checks/core-session-host/mutate.sh
O=../overrides/runtime/src
sh $M agent_events.rs 's/persistence\.live\.set_signals\(signals\.clone\(\)\)\?;//' plugins::session_host
sh $M ${O}/sqlite_sessions/live.rs 's/if session\.is_some_and\(\|session\| !Arc::ptr_eq\(session, &writer\)\) \{/if false {/' plugins::session_host
echo MUTANTS-DONE
