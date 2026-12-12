#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation check, round 5: env-switched mutations (MUT=...) in a copy, one build, restore the symlink.
C=$DSH_FACTORY/dsh-rust-port-checks/core-agentflow; A=$C/runtime/src/plugins/agentflow
W=$C/scratch/wip; rm $A && cp -R $W $A
M='std::env::var("MUT").as_deref() == Ok'
# a5: neither lending to observers nor applying the inbox at turn start
perl -0pi -e "s/        let _lend = self\.dispatch\.lend\(&agent\.id\(\)\);\n        for listener in self\.ctx\.listeners_for/        let _lend = if $M(\"a5\") || $M(\"lend1\") { None } else { Some(self.dispatch.lend(\&agent.id())) };\n        for listener in self.ctx.listeners_for/" $A/goal.rs
perl -0pi -e "s/            \.map_err\(\|_\| HarnessError::new\(\"Error\", REENTRANT_APPEND, \"\"\)\)\?;\n        turn\.drain\(\|event\| self\.apply_goal_change_event\(agent, event\)\);/            .map_err(|_| HarnessError::new(\"Error\", REENTRANT_APPEND, \"\"))?;\n        if !($M(\"a5\")) { turn.drain(|event| self.apply_goal_change_event(agent, event)); }/" $A/goal.rs
# cyc1: a cycle into a publishing dispatcher is not refused
perl -0pi -e "s/                Some\(\(holder, _\)\) if Self::waits_on\(&table, holder, me\) => \{\n                    if refused \{/                Some((holder, _)) if Self::waits_on(\&table, holder, me) => {\n                    if refused \&\& !($M(\"cyc1\")) {/" $A/dispatcher.rs
# pub1: the committer's own activation edge is not published as a publication
perl -0pi -e "s/            let _publishing = self\.dispatch\.publishing\(&agent\.id\(\)\);\n            if let Ok\(turn\)/            let _publishing = if $M(\"pub1\") { None } else { Some(self.dispatch.publishing(\&agent.id())) };\n            if let Ok(turn)/" $A/goal.rs
# und1: an own event the committer applied is treated as external when delivered
perl -0pi -e "s/None if runtime\.own_undelivered\.remove\(&seq\) => None,/None if !($M(\"und1\")) \&\& runtime.own_undelivered.remove(\&seq) => None,/" $A/goal.rs
# drv1: install without the stopping check; drv2: no retraction after a late unload
perl -0pi -e "s/            if state\.stopping \{\n                return false;\n            \}\n            state\.attempt = Some\(attempt\);/            if state.stopping \&\& !($M(\"drv1\")) {\n                return false;\n            }\n            state.attempt = Some(attempt);/" $A/goal_round_driver.rs
perl -0pi -e "s/if queued\.is_ok\(\) && self\.with_state\(agent, \|state\| state\.stopping\)/if queued.is_ok() \&\& !($M(\"drv2\")) \&\& self.with_state(agent, |state| state.stopping)/" $A/goal_round_driver.rs
# ovf1: overflow never retries
perl -0pi -e "s/if input\.failure\[\"code\"\] != CONTEXT_WINDOW_EXCEEDED_CODE \|\| aborted\(&input\.signal\)/if $M(\"ovf1\") || input.failure[\"code\"] != CONTEXT_WINDOW_EXCEEDED_CODE || aborted(\&input.signal)/" $A/compaction_basic.rs
# plan1: approval does not queue the exit
perl -0pi -e "s/        self\.pending\.lock\(\)\.unwrap\(\)\.insert\(key\(agent\), Intent \{ active: false, narrate: false \}\);/        if !($M(\"plan1\")) { self.pending.lock().unwrap().insert(key(agent), Intent { active: false, narrate: false }); }/" $A/plan_mode.rs
for m in a5 lend1 cyc1 pub1 und1 drv1 drv2 ovf1 plan1; do printf "%s " $m; grep -o "Ok(\"$m\")" $A/*.rs | wc -l; done
cd $C/runtime && CARGO_TARGET_DIR=$C/target $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib --no-run > $C/mutate5-build.log 2>&1
rm -rf $A && ln -s $W $A
touch $W/*.rs
grep -E "^error" -A8 $C/mutate5-build.log | head -30
B=$(ls -t $C/target/debug/deps/ported_runtime-* | grep -v '\.d$' | head -1)
run() { printf "== MUT=%s %s: " "$1" "$2"; MUT=$1 perl -e 'alarm 300; exec @ARGV' $B "$2" 2>&1 | grep -E "test result|FAILED" | tr '\n' ' '; echo " (exit $?)"; }
run none agentflow
run a5 agentflow::tests::host::nested_edit_after_an_external_change
run lend1 agentflow::tests::host::observer_joining_a_worker
run cyc1 agentflow::tests::host::cycle_mutation_into_a_publishing_goal
run pub1 agentflow::tests::host::activation_edge_published_by_the_committer
run und1 agentflow::tests::host::activation_edge_published_by_the_committer
run drv1 agentflow::tests::host::drive_after_the_unload_snapshot
run drv2 agentflow::tests::host::driver_unload_cancels_a_queued_round
run ovf1 agentflow::tests::host::context_overflow_compacts_and_retries
run plan1 agentflow::tests::host::exit_plan_mode_reviews_the_plan
