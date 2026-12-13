set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp3
cd ~/factory/dsh-rust-port-checks/rust-spine/work
F="plugins::agent_loop::tests::lifecycle::resolved_call"
f=runtime/src/plugins/agent_loop.rs; cp $f $T/keep/m5b.rs
python3 - $f <<'PY'
import sys; p=sys.argv[1]; s=open(p).read(); o='        Ok(header["config"]["maxTokens"].as_u64())'; assert s.count(o)==1; open(p,'w').write(s.replace(o,'        Ok(None)'))
PY
$Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result"
cp $T/keep/m5b.rs $f; cmp $T/keep/m5b.rs $f && echo restored
