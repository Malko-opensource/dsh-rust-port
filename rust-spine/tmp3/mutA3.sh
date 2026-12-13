set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp3
cd ~/factory/dsh-rust-port-checks/rust-spine/work
F="plugin_host::registries::system_prompt plugin_host::registries::commands::input_tests plugins::agent_loop::tests::lifecycle::disposed_prompt"
mut() {
  k=$T/keep/$(echo $1 | tr / _); cp runtime/src/$1 $k
  python3 - "runtime/src/$1" "$2" "$3" <<'PY'
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,(p,o); open(p,'w').write(s.replace(o,n))
PY
  echo "== mutant $1: $(echo "$2" | head -c 70)"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result|^error" | head -3
  cp $k runtime/src/$1; cmp $k runtime/src/$1 && echo restored
}
R=plugin_host/registries/system_prompt.rs
A=system_prompt.rs
C=plugin_host/registries/commands.rs
mut $R "*registration.disposed_at.lock().unwrap() = Some(registry.disposals);" "let _ = registry.disposals;"
mut $R "if last.is_none_or(|last| at > last) {" "if last.is_none_or(|last| at < last) {"
mut $R "                            retired = None;
                            break;" "                            continue;"
mut $R "if complete.len() > 1 {" "if complete.len() > 2 {"
mut $R "if has_complete && !lifecycle.complete {" "if false && has_complete && !lifecycle.complete {"
mut $R ".retirement.clone().unwrap_or_else(|| {" ".replacement.clone().unwrap_or_else(|| {"
mut $A ".filter(|section| !section.retired() || previous.contains_key(&section.section.name))" ".filter(|_| true)"
mut $A "if complete != self.complete {" "if false {"
mut $A ".filter(|notice| !notice.0.is_empty())" ".filter(|_| true)"
mut $A "            } else if complete {
                \"From this point onward, the following complete" "            } else if false {
                \"From this point onward, the following complete"
mut $A "                Kind::Retired => {
                    parts.retirement(&section.section);
                    continue;" "                Kind::Retired => {
                    continue;"
mut plugins/agent_loop.rs "Presentation::from_admission(assembly.admission)" "Presentation::from_admission(assembly.admission.into_iter().filter(|s| !s.retire))"
mut $C "if hint.as_ref().is_some_and(|hint| hint.trim().is_empty()) {" "if false {"
mut $C "value.insert(\"input\".into(), input.into());" "let _ = input;"
