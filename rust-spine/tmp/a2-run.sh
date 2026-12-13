set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp
cd ~/factory/dsh-rust-port-checks/rust-spine/work
$Q test --offline --manifest-path runtime/Cargo.toml --lib --no-fail-fast -- --skip plugins::agentflow::tests::host::external_change_is_never_stranded_on_release > $T/lib-after-A2.log 2>&1
grep "^test result" $T/lib-after-A2.log
F="plugin_host::registries::projections plugins::session_host::live_tests::plugin_host"
mut() { # rel-file old new
  python3 - "runtime/src/$1" "$2" "$3" <<'PY'
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,(p,o); open(p,'w').write(s.replace(o,n))
PY
  echo "== mutant $1: $(echo "$2" | head -c 70)"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result|^test .*FAILED" | head -8
  k=$T/$(echo $1 | tr / _).keep; cp $k runtime/src/$1; cmp $k runtime/src/$1 && echo restored
}
P=plugin_host/registries/projections.rs
mut $P "                    if cell.view.as_ref() == Some(&view) {
                        return Ok(None);
                    }" ""
mut $P "            .filter(|registration| registration.unit.summary().is_some())
            .filter(|registration| keys.is_none_or" "            .filter(|registration| keys.is_none_or"
mut $P "                service.listeners.lock().unwrap().changed.retain(|(known, _)| *known != id);" ""
mut $P "                Some(existing) if existing.unit.summary() != unit.summary() => {" "                Some(existing) if false && existing.unit.summary() != unit.summary() => {"
mut $P "                    if !observed {
                        cell.view = None;
                        return Ok(None);
                    }" ""
mut $P "            .filter(|registration| registration.unit.summary() == Some(true))" "            .filter(|registration| registration.unit.summary().is_some())"
mut projection_fold.rs "        let Some(live) = &self.live else {" "        let Some(live) = None::<&std::sync::Arc<crate::plugin_host::registries::projections::SessionProjections>> else {"
mut plugins/core.rs "            if let Err(error) = projections.drive(agent, event) {" "            if let Err(error) = Ok::<(), String>(()) {"
mut plugins/session_host/agent_events.rs "            self.projections = self.projections.take().map(|registry| registry.with_live(projections));" "            let _ = projections;"
