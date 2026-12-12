#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation check, round 3: env-switched mutations (MUT=...) in a copy, one build, restore the symlink.
C=$DSH_FACTORY/dsh-rust-port-checks/core-agentflow; A=$C/runtime/src/plugins/agentflow
W=$C/scratch/wip; rm $A && cp -R $W $A
M='std::env::var("MUT").as_deref() == Ok'
# p1: no publication refusal (goal mutate and agentflow append)
perl -0pi -e "s/if publishing\(agent\) \{/if publishing(agent) && !($M(\"p1\")) {/" $A/goal.rs
perl -0pi -e "s/if self\.0\.publishing_on_current_thread\(\) \{/if self.0.publishing_on_current_thread() && !($M(\"p1\")) {/" $A/interim_host.rs
# a1: no superseded skip (own late event counts as external)
perl -0pi -e "s/None if seq <= runtime\.last_own_seq => None,/None if seq <= runtime.last_own_seq \&\& !($M(\"a1\")) => None,/" $A/goal.rs
# a4: the listener never claims the pending activation
perl -0pi -e "s/\.find\(\|pending\| pending\.key == key\)/.find(|pending| pending.key == key \&\& !($M(\"a4\")))/" $A/goal.rs
# o1: observers not contained
perl -0pi -e "s/if let Err\(panic\) = catch_unwind\(AssertUnwindSafe\(\|\| listener\(agent, notification\)\)\) \{/if $M(\"o1\") { listener(agent, notification); }\n            if let Err(panic) = catch_unwind(AssertUnwindSafe(|| if !($M(\"o1\")) { listener(agent, notification) })) {/" $A/goal.rs
# l1: inbox check and release in two critical sections
perl -0pi -e "s/                        None => \{\n                            slot\.owner = None;\n                            self\.dispatchers\.released\.notify_all\(\);\n                            return;\n                        \}/                        None if $M(\"l1\") => {\n                            drop(table);\n                            std::thread::yield_now();\n                            let mut table = self.dispatchers.lock();\n                            table.slots.get_mut(\&self.id).expect(\"slot\").owner = None;\n                            self.dispatchers.released.notify_all();\n                            return;\n                        }\n                        None => {\n                            slot.owner = None;\n                            self.dispatchers.released.notify_all();\n                            return;\n                        }/" $A/dispatcher.rs
# h1: handle stored after the lock is released; h2: replacement overwrites; h3: unload does not await runs
perl -0pi -e "s/        let started = self\.with_state\(agent, \|state\| \{/        let mut late = None;\n        let started = self.with_state(agent, |state| {/" $A/goal_round_driver.rs
perl -0pi -e "s/            state\.runs\.push\(handle\);\n/            if $M(\"h1\") { late = Some(handle); } else if $M(\"h2\") { state.runs = vec![handle]; } else { state.runs.push(handle); }\n/" $A/goal_round_driver.rs
perl -0pi -e "s/(            self\.runs_at_release\.lock\(\)\.unwrap\(\)\.push\(runs\);\n        \}\n)/\$1        if let Some(handle) = late { self.with_state(agent, |state| state.runs.push(handle)); }\n/" $A/goal_round_driver.rs
perl -0pi -e "s/        for run in runs \{\n            let _ = run\.await;/        for run in runs {\n            if $M(\"h3\") { continue; }\n            let _ = run.await;/" $A/goal_round_driver.rs
for m in p1 a1 a4 o1 l1 h1 h2 h3; do printf "%s " $m; grep -l "Ok(\"$m\")" $A/*.rs | wc -l; done
cd $C/runtime && CARGO_TARGET_DIR=$C/target $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib --no-run > $C/mutate3-build.log 2>&1
rm -rf $A && ln -s $W $A
touch $W/*.rs
grep -E "^error" -A8 $C/mutate3-build.log | head -30
B=$(ls -t $C/target/debug/deps/ported_runtime-* | grep -v '\.d$' | head -1)
run() { printf "== MUT=%s %s: " "$1" "$2"; MUT=$1 perl -e 'alarm 120; exec @ARGV' $B "$2" 2>&1 | grep -E "test result|FAILED" | tr '\n' ' '; echo " (exit $?)"; }
run none agentflow::tests::host
run p1 agentflow::tests::host::nested_goal_mutation
run a1 agentflow::tests::host::goal_activation_survives
run a1 agentflow::tests::host::external_change
run a4 agentflow::tests::host::nested_goal_mutation
run o1 agentflow::tests::host::panicking
run l1 agentflow::tests::host::external_change
run h1 agentflow::tests::host::driver_unload
run h2 agentflow::tests::host::driver_unload
run h3 agentflow::tests::host::driver_unload
