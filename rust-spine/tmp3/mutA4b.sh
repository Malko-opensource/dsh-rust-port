set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp3
cd ~/factory/dsh-rust-port-checks/rust-spine/work
F="schedule_activity::delivery::tests::a_spine desktop_sessions::tests::a_reminder"
mut() {
  k=$T/keep/m4b_$(echo $1 | tr / _); cp runtime/src/$1 $k
  python3 - "runtime/src/$1" "$2" "$3" <<'PY'
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,(p,o); open(p,'w').write(s.replace(o,n))
PY
  echo "== mutant $1: $(echo "$2" | head -c 70)"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result|^error" | head -3
  cp $k runtime/src/$1; cmp $k runtime/src/$1 && echo restored
}
mut schedule_activity/delivery.rs "|| writer.has_open_turn().map_err(RunError::Storage)?" "|| false"
mut desktop_sessions.rs "                Ok(agent) => agent.wake()," "                Ok(agent) => { let _ = agent; }"
mut desktop_sessions.rs "            match this.resolve(&header, None).await {" "            match Err::<Arc<Agent>, String>(String::new()) {"
