set -u
export PATH=$HOME/.cargo/bin:$PATH
Q=~/factory/dsh-rust-port-checks/integrator/cargo-q.sh
T=~/factory/dsh-rust-port-checks/rust-spine/tmp
cd ~/factory/dsh-rust-port-checks/rust-spine/work
F="plugin_host::registries::projections plugins::session_host::live_tests::plugin_host"
mut() { # rel-file old new
  python3 - "runtime/src/$1" "$2" "$3" <<'PY'
import sys; p,o,n=sys.argv[1:4]; s=open(p).read(); assert s.count(o)==1,(p,o); open(p,'w').write(s.replace(o,n))
PY
  echo "== mutant $1: $(echo "$2" | head -c 70)"; $Q test --offline --manifest-path runtime/Cargo.toml --lib -- $F 2>&1 | grep -E "^test result|^test .*FAILED|^error" | head -8
  k=$T/$(echo $1 | tr / _).keep; cp $k runtime/src/$1; cmp $k runtime/src/$1 && echo restored
}
P=plugin_host/registries/projections.rs
mut $P "cells.entry((agent.id(), unit.key(), unit.generation))" "cells.entry((agent.id(), unit.key(), 0))"
mut $P "            // The compared view is kept: a change folded here is published by
            // the next drive whose view differs from the last published one.
            cell.cursor += 1;" "            cell.view = None;
            cell.cursor += 1;"
mut $P "                    if cell.view.as_ref() == Some(&view) {
                        return Ok(None);
                    }" ""
mut $P "            .filter(|registration| registration.unit.summary().is_some())
            .filter(|registration| keys.is_none_or" "            .filter(|registration| keys.is_none_or"
mut $P "                    listeners.changed.retain(|(known, _)| *known != id);" ""
mut $P "                    listeners.event.retain(|(known, _)| *known != id);" ""
mut $P "                Some(existing) if existing.unit.summary() != unit.summary() => {" "                Some(existing) if false && existing.unit.summary() != unit.summary() => {"
mut $P "                    if !observed {
                        cell.view = None;
                        return Ok(None);
                    }" ""
mut $P "            .filter(|registration| registration.unit.summary() == Some(true))" "            .filter(|registration| registration.unit.summary().is_some())"
mut $P "                .filter(|registration| registration.unit.generation == generation)" ""
mut projection_fold.rs "        let Some(live) = &self.live else {" "        let Some(live) = None::<&std::sync::Arc<crate::plugin_host::registries::projections::SessionProjections>> else {"
mut plugins/core.rs "            if let Err(error) = projections.drive(agent, event) {" "            if let Err(error) = Ok::<(), String>(()) {"
mut plugins/session_host/agent_events.rs "            self.projections = self.projections.take().map(|registry| registry.with_live(projections));" "            let _ = projections;"
$Q test --offline --manifest-path runtime/Cargo.toml --lib --no-fail-fast -- --skip plugins::agentflow::tests::host::external_change_is_never_stranded_on_release > $T/lib-after-A2.log 2>&1
grep "^test result" $T/lib-after-A2.log
$Q check --offline --manifest-path runtime/Cargo.toml --lib --tests > $T/check-A2.log 2>&1; echo "runtime check EXIT $?"
$Q check --offline --manifest-path desktop/Cargo.toml > $T/dcheck-A2.log 2>&1; echo "desktop check EXIT $?"
$Q build --offline --manifest-path runtime/Cargo.toml --bin dsh 2>&1 | tail -1; cp runtime/target/debug/dsh ../dsh-a2 && echo copied
