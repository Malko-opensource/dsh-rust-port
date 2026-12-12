#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation check: copy agentflow into the farm, break four behaviours, build and run, restore the symlink.
C=$DSH_FACTORY/dsh-rust-port-checks/core-agentflow; A=$C/runtime/src/plugins/agentflow
rm $A && cp -R $DSH_FACTORY/dsh-rust-port/runtime/src/plugins/agentflow $A
perl -pi -e 's/if chars \+ line_chars > max_chars \{/if chars + line_chars >= max_chars + 1000 {/' $A/todo.rs
perl -pi -e 's/Retention::Ratio\(ratio\) => \(message_budget \* ratio\)\.floor\(\),/Retention::Ratio(ratio) => (message_budget * ratio).ceil(),/' $A/compaction_basic.rs
perl -pi -e 's/let marker = if intersects && !marker_inserted \{/let marker = if intersects {/' $A/tool_result_pruner.rs
perl -pi -e 's/"tool\/result" => -1,/"tool\/result" => 0,/' $A/compaction.rs
perl -pi -e 's/state\.rounds_started = source\.round;/state.rounds_started = source.round + 1;/' $A/goal.rs
diff -r $DSH_FACTORY/dsh-rust-port/runtime/src/plugins/agentflow $A | grep -c "^<"
cd $C/runtime && CARGO_TARGET_DIR=$C/target $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib --no-run > $C/mutate-build.log 2>&1
rm -rf $A && ln -s $DSH_FACTORY/dsh-rust-port/runtime/src/plugins/agentflow $A
# The copy was newer than the sources: touch them so the next build is not a stale no-op.
touch $DSH_FACTORY/dsh-rust-port/runtime/src/plugins/agentflow/*.rs
grep -E "^error" $C/mutate-build.log | head -3
$C/target/debug/deps/ported_runtime-7723501884133dec agentflow 2>&1 | grep -E "FAILED|test result"
