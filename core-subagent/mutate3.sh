#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# sub1 mutation check: every mutation below breaks one behaviour; all run in one build
# (build slots are scarce). Each is mapped to the test that must fail. Restores the symlink.
C=$DSH_FACTORY/dsh-rust-port-checks/core-subagent; A=$C/runtime/src/plugins/subagent; S=$DSH_FACTORY/dsh-rust-port/runtime/src/plugins/subagent
rm $A && cp -R $S $A
m() { f=$1; cp $A/$f $C/scratch/before; perl -0pi -e "$2" $A/$f; if cmp -s $C/scratch/before $A/$f; then echo "NOT APPLIED: $f $2"; fi; }
# earlier tier-2 set
m activation.rs 's/if slots.len\(\) as u64 >= capacity \{/if slots.len() as u64 > capacity {/'
m manager.rs 's/state.draining = true;/state.draining = false;/'
m structured.rs 's/^        if state.captured.is_none\(\) && state.pending.is_none\(\) \{/        if true {/m'
m tool_subagent.rs 's/names.join\(" or "\)/names.join(" and ")/'
m tool_list_models.rs 's/because the `llm` service is unavailable/because llm is unavailable/'
m session_host_binding.rs 's/code: Some\(error.code.into\(\)\)/code: None/'
# sub1 additions
m service.rs 's/            effect.dispose\(\);\n            return Err\(Failure::Other\(thrown\)\);/            return Err(Failure::Other(thrown));/'
m providers.rs 's/if let Err\(error\) = teardown.teardown\(\).await \{/if let Err(error) = Ok::<(), super::error::Failure>(()) {/'
m activation.rs 's/state.work_failure = Some\(Failure::Type\(error\)\);/let _ = error;/'
m manager.rs 's/let Some\(manager\) = disposals.upgrade\(\) else \{ return \};/let Some(manager) = disposals.upgrade() else { return };\n                if true { return }/'
m tool_plugins.rs 's/None \| Some\(Value::Null\) => Ok\(true\),/None | Some(Value::Null) => Ok(false),/'
m service.rs 's/tools.remove\(index\);/let _ = index;/'
m tool_control.rs 's/for subscription in self.0.drain\(..\) \{\n            subscription.dispose\(\);/for subscription in self.0.drain(..) {\n            std::mem::forget(subscription);/'
m archive_admission.rs 's/ancestors.iter\(\).any\(\|id\| archived.contains\(id\)\)/ancestors.iter().all(|id| archived.contains(id))/'
m assistant_output.rs 's/return Err\("stream is not iterable".into\(\)\);/return Ok(String::new());/'
# sub2 additions
m names.rs 's/release: Mutex<Option<Box<dyn FnOnce\(\) \+ Send>>>,/release: Box<dyn Fn() + Send + Sync>,/; s/let release = self.release.lock\(\).unwrap\(\).take\(\);\n        if let Some\(release\) = release \{\n            release\(\)\n        \}/(self.release)()/; s/release: Mutex::new\(Some\(Box::new\(move \|\| \{/release: Box::new(move || {/; s/\}\)\)\),\n        \}\)/}),\n        })/'
m manager.rs 's/if let Some\(release\) = self.0.take\(\) \{\n            release\(\);/if let Some(_release) = self.0.take() {/'
m tool_control.rs 's/            Err\(error\) => error,\n            Ok\(_\) => wait_error/            Err(_) => wait_error(WAIT_ROOT_CALL_UNAVAILABLE, WAIT_UNAVAILABLE),\n            Ok(_) => wait_error/'
m tool_control.rs 's/Failure::Wait \{ code, .. \} => \("AgentWaitError"/Failure::Wait { code, .. } => ("WaitError"/'
m tool_control.rs 's/ToolOutcome \{ meta, ..ToolOutcome::success\(content, value\) \}/{ let _ = value; ToolOutcome { meta, content, ..ToolOutcome::default() } }/'
m tool_control.rs 's/self.wait\(agent, &exec.root_call_id, /self.wait(agent, &exec.call_id, /'
m manager.rs 's/let release = held.0.take\(\).expect/let release = held.0.clone().expect/'
diff -r $S $A | grep -c "^<"
cd $C/runtime && $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib plugins::subagent > $C/mutate3-build.log 2>&1
rm -rf $A && ln -s $S $A
ls -la $C/runtime/src/plugins/subagent
grep -E "^error" $C/mutate3-build.log | head -3
grep -E "FAILED|test result" $C/mutate3-build.log | head -60
