#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation check, round 4: env-switched mutations (MUT=...) in a copy, one build, restore the symlink.
C=$DSH_FACTORY/dsh-rust-port-checks/core-agentflow; A=$C/runtime/src/plugins/agentflow
W=$C/scratch/wip; rm $A && cp -R $W $A
M='std::env::var("MUT").as_deref() == Ok'
# l1: inbox check and release in two critical sections
perl -0pi -e "s/                        None => \{\n                            slot\.owner = None;\n                            self\.dispatchers\.released\.notify_all\(\);\n                            return;\n                        \}/                        None if $M(\"l1\") => {\n                            drop(table);\n                            std::thread::yield_now();\n                            let mut table = self.dispatchers.lock();\n                            table.slots.get_mut(\&self.id).expect(\"slot\").owner = None;\n                            self.dispatchers.released.notify_all();\n                            return;\n                        }\n                        None => {\n                            slot.owner = None;\n                            self.dispatchers.released.notify_all();\n                            return;\n                        }/" $A/dispatcher.rs
# r1: repeat chains keyed by agent id only
perl -0pi -e "s/let chain = \(agent\.to_owned\(\), instance\);/let chain = (agent.to_owned(), if $M(\"r1\") { 0 } else { instance });/" $A/repeat_tool_reminder.rs
# j1: toolHistory compares serde text
perl -0pi -e "s/\*name == name_of\(tool\) && js_stringify\(before\) != js_stringify\(tool\)/*name == name_of(tool) \&\& (if $M(\"j1\") { before.to_string() != tool.to_string() } else { js_stringify(before) != js_stringify(tool) })/" $A/compaction_basic.rs
# s1: an invalid summarizer chunk does not fail at once
perl -0pi -e "s/            assembler\.push\(&chunk\)\.map_err\(CompactionError::plain\)\?;/            if let Err(error) = assembler.push(\&chunk) { if !($M(\"s1\")) { return Err(CompactionError::plain(error)); } }/" $A/compaction_basic.rs
# h1: handle stored after the lock is released; h2: replacement overwrites; h3: unload does not await runs
perl -0pi -e "s/        let started = self\.with_state\(agent, \|state\| \{/        let mut late = None;\n        let started = self.with_state(agent, |state| {/" $A/goal_round_driver.rs
perl -0pi -e "s/            state\.runs\.push\(handle\);\n/            if $M(\"h1\") { late = Some(handle); } else if $M(\"h2\") { state.runs = vec![handle]; } else { state.runs.push(handle); }\n/" $A/goal_round_driver.rs
perl -0pi -e "s/(            self\.runs_at_release\.lock\(\)\.unwrap\(\)\.push\(runs\);\n        \}\n)/\$1        if let Some(handle) = late { self.with_state(agent, |state| state.runs.push(handle)); }\n/" $A/goal_round_driver.rs
perl -0pi -e "s/            for run in runs \{\n                let _ = run\.await;/            for run in runs {\n                if $M(\"h3\") { continue; }\n                let _ = run.await;/" $A/goal_round_driver.rs
for m in l1 r1 j1 s1 h1 h2 h3; do printf "%s " $m; grep -l "Ok(\"$m\")" $A/*.rs | wc -l; done
cd $C/runtime && CARGO_TARGET_DIR=$C/target $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib --no-run > $C/mutate4-build.log 2>&1
rm -rf $A && ln -s $W $A
touch $W/*.rs
grep -E "^error" -A8 $C/mutate4-build.log | head -30
B=$(ls -t $C/target/debug/deps/ported_runtime-* | grep -v '\.d$' | head -1)
run() { printf "== MUT=%s %s: " "$1" "$2"; MUT=$1 perl -e 'alarm 300; exec @ARGV' $B "$2" 2>&1 | grep -E "test result|FAILED" | tr '\n' ' '; echo " (exit $?)"; }
run none agentflow
for i in 1 2 3; do run none agentflow::tests::dispatcher_never_strands; done
for i in 1 2 3; do run l1 agentflow::tests::dispatcher_never_strands; done
run r1 agentflow::tests::repeat_chains_are_per_agent_instance
run j1 agentflow::tests::tool_history_redeclaration
run s1 agentflow::tests::host::summarizer_fails_on_the_first_invalid_chunk
run h1 agentflow::tests::host::driver_unload_awaits
run h2 agentflow::tests::host::driver_unload_awaits
run h3 agentflow::tests::host::driver_unload_awaits
