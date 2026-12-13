set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp3
cd ~/factory/dsh-rust-port-checks/rust-spine/work
F="schedule_activity::delivery::tests::a_spine desktop_sessions::tests::queued"
mut() {
  k=$T/keep/m4_$(echo $1 | tr / _); cp runtime/src/$1 $k
  python3 - "runtime/src/$1" "$2" "$3" <<'PY'
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,(p,o); open(p,'w').write(s.replace(o,n))
PY
  echo "== mutant $1: $(echo "$2" | head -c 70)"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result|^error" | head -3
  cp $k runtime/src/$1; cmp $k runtime/src/$1 && echo restored
}
mut plugins/agent_loop.rs "destination: if aborted { InboxTarget::NextTurn } else { InboxTarget::NextStep }," "destination: InboxTarget::NextTurn,"
mut plugins/agent_loop.rs "                QueueChange::Steer {
                    running," "                QueueChange::Steer {
                    running: false && running,"
mut desktop_sessions.rs "                        running.insert(id);" "                        let _ = id;"
mut schedule_activity/delivery.rs "(targets.running.as_ref().is_some_and(|running| running(&held.session))" "(false"
mut schedule_activity/delivery.rs "                                || super::destination::has_message(" "                                || false && super::destination::has_message("
mut desktop_sessions.rs "QueueError::NotFound => {
                PromptFailure::new(\"session/queue-item-not-found\"" "QueueError::NotFound => {
                PromptFailure::new(\"session/agent-busy\""
