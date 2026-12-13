set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp3
cd ~/factory/dsh-rust-port-checks/rust-spine/work
F="plugins::agent_loop::tests::lifecycle::resolved_call plugins::agent_loop::tests::lifecycle::a_thrown plugins::leaves2::checkpoint_policy"
mut() {
  k=$T/keep/m5_$(echo $1 | tr / _); cp runtime/src/$1 $k
  python3 - "runtime/src/$1" "$2" "$3" <<'PY'
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,(p,o); open(p,'w').write(s.replace(o,n))
PY
  echo "== mutant $1: $(echo "$2" | head -c 70)"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result|^error" | head -3
  cp $k runtime/src/$1; cmp $k runtime/src/$1 && echo restored
}
A=plugins/agent_loop.rs
mut $A "                    .and_then(|selection| selection.reasoning_effort)," "                    .and_then(|_selection| None),"
mut $A "if proposed.max_tokens.is_none() && resolved.max_tokens.is_some() {" "if false {"
mut $A "                call_json.insert(\"reasoningEffort\".into(), effort.clone().into());" "                let _ = effort;"
mut $A "                Err(failure) => return Err(settlement(failure))," "                Err(_) => (proposed, json!({})),"
mut $A "                    Some(error) => Err(error)," "                    Some(_) => attempt.push(time, &chunk),"
mut $A "        let raw = self.session.request_context().ok().flatten()?;" "        let raw = None::<Box<serde_json::value::RawValue>>?;"
mut plugins/leaves2/checkpoint_policy.rs "                    Err(error) => return Some(thrown_chunk(&error))," "                    Err(error) => return Some(crate::plugin_host::registries::llm::failure_chunk(&error, \"UNKNOWN\", false)),"
