#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation batch for the Grok sesshost2 fixes: each mutant undoes one fix.
M=$DSH_FACTORY/dsh-rust-port-checks/core-session-host/mutate.sh
O=../overrides/runtime/src
sh $M control.rs 's/let observed = writer\.observe\(\|snapshot\| \{\n(\s+)let subscription = self\.subscribe_for_projections\(\);/let subscription = self.subscribe_for_projections();\n$1let observed = writer.observe(|snapshot| {/' plugins::session_host
sh $M events.rs 's/session\.as_ref\(\)\.and_then\(\|session\| json\(&self\.agent_session_summary\(session\)\)\)/self.summary_for(signal.session_id()).as_ref().and_then(json)/' plugins::session_host
sh $M agent_events.rs 's/let session = live\.agent_session\(&id, None, Some\(agent\.status\(\) == AgentStatusKind::Running\)\);/let session = { let _ = (\&live, \&agent); None };/' plugins::session_host
sh $M agent_events.rs 's/persistence\.live\.set_signals\(signals\.clone\(\)\)\?;//' plugins::session_host
sh $M ${O}/session_files.rs 's/let revision = file_revision\(&path\)\?;/let revision: Option<String> = { let _ = file_revision; None };/' plugins::session_host
sh $M ${O}/sqlite_sessions/live.rs 's/if session\.is_some_and\(\|session\| !Arc::ptr_eq\(session, &writer\)\) \{/if false {/' plugins::session_host
echo MUTANTS-DONE
