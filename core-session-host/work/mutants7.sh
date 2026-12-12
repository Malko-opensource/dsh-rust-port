#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation batch for the Grok sesshost3 fixes.
M=$DSH_FACTORY/dsh-rust-port-checks/core-session-host/mutate.sh
O=../overrides/runtime/src
sh $M control.rs 's/\.take\(first_queued\.unwrap_or\(usize::MAX\)\)/.take(usize::MAX)/' plugins::session_host
sh $M control.rs 's/if created \{/if false {/' plugins::session_host
sh $M control.rs 's/subscription\.close\(\);\n(\s+)return Some\(Err\(error\.into_ipc\(\)\)\);/let _ = error;\n$1continue;/' plugins::session_host
sh $M ${O}/live_agents.rs 's/sessions\.agent_session\(key, agent\.session\.as_ref\(\), None\)\);/sessions.agent_session(key, agent.session.as_ref(), None)).filter(|_| false);/' plugins::session_host
sh $M ${O}/session_files.rs 's/generations\.push\(path\.clone\(\)\);//' plugins::session_host
echo MUTANTS-DONE
