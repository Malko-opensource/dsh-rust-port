#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Tier-2 mutation check: one broken behaviour per manager/service/tool test; restores the symlink.
C=$DSH_FACTORY/dsh-rust-port-checks/core-subagent; A=$C/runtime/src/plugins/subagent; S=$DSH_FACTORY/dsh-rust-port/runtime/src/plugins/subagent
rm $A && cp -R $S $A
perl -pi -e 's/if slots.len\(\) as u64 >= capacity \{/if slots.len() as u64 > capacity {/' $A/activation.rs
perl -pi -e 's/if caller.id\(\) == target \{/if false \&\& caller.id() == target {/' $A/manager.rs
perl -pi -e 's/state.draining = true;/state.draining = false;/' $A/manager.rs
perl -pi -e 's/return Ok\(MemberNames \{ self_name: ROOT_AGENT_NAME.into\(\), parent: None \}\);/return Ok(MemberNames { self_name: "root".into(), parent: None });/' $A/manager.rs
perl -pi -e 's/if !\*activation.accepted.lock\(\).unwrap\(\) \|\| activation.delivery == Delivery::Caller \{/if true {/' $A/manager.rs
perl -pi -e 's/^        if state.captured.is_none\(\) && state.pending.is_none\(\) \{/        if true {/' $A/structured.rs
perl -pi -e 's/names.join\(" or "\)/names.join(" and ")/' $A/tool_subagent.rs
perl -pi -e 's/if providers.contains_key\(&name\) \{/if false \&\& providers.contains_key(\&name) {/' $A/service.rs
perl -pi -e 's/!seen.as_ref\(\).is_some_and/true || !seen.as_ref().is_some_and/' $A/tool_control.rs
perl -pi -e 's/because the `llm` service is unavailable/because llm is unavailable/' $A/tool_list_models.rs
perl -pi -e 's/code: Some\(error.code.into\(\)\)/code: None/' $A/session_host_binding.rs
diff -r $S $A | grep -c "^<"
cd $C/runtime && $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib plugins::subagent > $C/mutate2-build.log 2>&1
rm -rf $A && ln -s $S $A
grep -E "^error" $C/mutate2-build.log | head -3
grep -E "FAILED|test result|panicked" $C/mutate2-build.log | head -40
