#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Single mutation: the slot guard stays armed after the activation takes the slot.
# (Run alone: mutate3.sh's SlotHold-drop mutation masks it.)
C=$DSH_FACTORY/dsh-rust-port-checks/core-subagent; A=$C/runtime/src/plugins/subagent; S=$DSH_FACTORY/dsh-rust-port/runtime/src/plugins/subagent
rm $A && cp -R $S $A
perl -0pi -e 's/let release = held.0.take\(\).expect/let release = held.0.clone().expect/' $A/manager.rs
cmp -s $S/manager.rs $A/manager.rs && echo "NOT APPLIED"
cd $C/runtime && $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib plugins::subagent::tests_manager::a_ > $C/mutate4-build.log 2>&1
rm -rf $A && ln -s $S $A
grep -E "^error|test result|FAILED$" $C/mutate4-build.log | head
