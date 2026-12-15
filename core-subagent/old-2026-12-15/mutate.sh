#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation check: copy subagent into the farm, break key behaviours, build and run the tests, restore the symlink.
C=$DSH_FACTORY/dsh-rust-port-checks/core-subagent; A=$C/runtime/src/plugins/subagent; S=$DSH_FACTORY/dsh-rust-port/runtime/src/plugins/subagent
rm $A && cp -R $S $A
perl -pi -e 's/if !matches!\(key.as_str\(\), "version" \| "childId" \| "childCreatedAt"\)/if !matches!(key.as_str(), "version" | "childId")/' $A/catalog.rs
perl -pi -e 's/Some\("blocked"\) => StopReason::Refusal,/Some("blocked") => StopReason::Error,/' $A/lifecycle.rs
perl -pi -e 's/state.dropped_unrun = state.dropped_unrun \|\| inserted_empty;/state.dropped_unrun = true;/' $A/consumed_work.rs
perl -pi -e 's/if route_changed && !effort_named \{/if false \&\& route_changed \&\& !effort_named {/' $A/child_agent.rs
perl -pi -e 's/let mut prefix = MAX_SUBAGENT_DIAGNOSTIC_BYTES - DIAGNOSTIC_TRUNCATION_SUFFIX.len\(\);/let mut prefix = MAX_SUBAGENT_DIAGNOSTIC_BYTES - DIAGNOSTIC_TRUNCATION_SUFFIX.len() - 1;/' $A/out_of_process.rs
perl -pi -e 's/if text.encode_utf16\(\).count\(\) < 1 \{/if text.encode_utf16().count() < 2 {/' $A/zod.rs
perl -pi -e 's/if !seen.insert\(route.clone\(\)\) \{/if false \&\& !seen.insert(route.clone()) {/' $A/tool_model_selection.rs
perl -pi -e 's/if self.message.is_none\(\) && !text.is_empty\(\) \{/if !text.is_empty() {/' $A/assistant_output.rs
diff -r $S $A | grep -c "^<"
cd $C/runtime && $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib plugins::subagent > $C/mutate-build.log 2>&1
rm -rf $A && ln -s $S $A
grep -E "^error" $C/mutate-build.log | head -3
grep -E "FAILED|test result|panicked" $C/mutate-build.log | head -40
