#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation check, round 7: number ties and tool error identity.
C=$DSH_FACTORY/dsh-rust-port-checks/core-agentflow; A=$C/runtime/src/plugins/agentflow
W=$C/scratch/wip; rm $A && cp -R $W $A
M='std::env::var("MUT").as_deref() == Ok'
# t1: no tie-breaking
perl -0pi -e "s/    let digits = ties_to_even\(value\.abs\(\), digits, n\);/    let digits = if $M(\"t1\") { digits } else { ties_to_even(value.abs(), digits, n) };/" $A/repeat_tool_reminder.rs
# i1: thrown harness errors lose their identity
perl -0pi -e "s/    let info = \(!error\.code\.is_empty\(\)\)\.then/    let info = (!error.code.is_empty() \&\& !($M(\"i1\"))).then/" $A/mod.rs
for m in t1 i1; do printf "%s " $m; grep -o "Ok(\"$m\")" $A/*.rs | wc -l; done
cd $C/runtime && CARGO_TARGET_DIR=$C/target $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib --no-run > $C/mutate7-build.log 2>&1
rm -rf $A && ln -s $W $A
touch $W/*.rs
grep -E "^error" -A8 $C/mutate7-build.log | head -30
grep -A6 '^warning' $C/mutate7-build.log | grep -c 'plugins/agentflow/'
B=$(ls -t $C/target/debug/deps/ported_runtime-* | grep -v '\.d$' | head -1)
run() { printf "== MUT=%s %s: " "$1" "$2"; MUT=$1 perl -e 'alarm 400; exec @ARGV' $B "$2" 2>&1 | grep -E "test result|FAILED" | tr '\n' ' '; echo " (exit $?)"; }
run none agentflow
run none agentflow
run none agentflow
run t1 agentflow::tests::js_number_text_breaks_ties
run i1 agentflow::tests::host::exit_plan_mode_reviews_the_plan
