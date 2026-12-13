set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp3
cd ~/factory/dsh-rust-port-checks/rust-spine/work
F="plugin_host::registries::system_prompt::lifecycle_tests::allows"
cp runtime/src/system_prompt.rs $T/keep/sp2.rs
python3 - runtime/src/system_prompt.rs <<'PY'
import sys; p=sys.argv[1]; s=open(p).read(); o=".filter(|notice| !notice.0.is_empty())"; assert s.count(o)==1; open(p,'w').write(s.replace(o,".filter(|_| true)"))
PY
$Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result"
cp $T/keep/sp2.rs runtime/src/system_prompt.rs; cmp $T/keep/sp2.rs runtime/src/system_prompt.rs && echo restored
$Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result"
