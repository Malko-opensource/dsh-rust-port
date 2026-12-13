set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp3
cd ~/factory/dsh-rust-port-checks/rust-spine/work
F="plugin_host::registries::system_prompt"
mut() {
  k=$T/keep/m3_$(echo $1 | tr / _); cp runtime/src/$1 $k
  python3 - "runtime/src/$1" "$2" "$3" <<'PY'
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,(p,o); open(p,'w').write(s.replace(o,n))
PY
  echo "== mutant $1: $(echo "$2" | head -c 70)"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result|^error" | head -3
  cp $k runtime/src/$1; cmp $k runtime/src/$1 && echo restored
}
R=plugin_host/registries/system_prompt.rs
mut $R "                        forgotten.push(name.clone());
                        continue;" "                        forgotten.push(name.clone());"
mut $R "                    captured.shift_remove(&name);" "                    let _ = name;"
mut $R "let session = agent.id();" "let session = format!(\"{:p}\", Arc::as_ptr(agent));"
