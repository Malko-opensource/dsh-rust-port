#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Rebuild the symlink farm of the shared runtime with plugins/mod.rs patched to mount subagent.
C=$DSH_FACTORY/dsh-rust-port-checks/core-subagent; R=$DSH_FACTORY/dsh-rust-port
for e in $R/runtime/src/*; do n=$(basename $e); [ "$n" = plugins ] && continue; ln -sfn $e $C/runtime/src/$n; done
for e in $R/runtime/src/plugins/*; do n=$(basename $e); [ "$n" = mod.rs ] && continue; ln -sfn $e $C/runtime/src/plugins/$n; done
perl -0pe 's/pub mod agent_loop;/pub mod agent_loop;\npub mod session_host;\npub mod subagent;\n#[path = "subagent\/session_host_binding.rs"]\npub mod subagent_session_host_binding;/; s/(    if let Some\(plugin\) = interim::plugin\(name\))/    if let Some(plugin) = subagent::plugin(name) {\n        return Some(plugin);\n    }\n$1/' $R/runtime/src/plugins/mod.rs > $C/runtime/src/plugins/mod.rs
cp $R/runtime/Cargo.toml $R/runtime/Cargo.lock $C/runtime/
for n in build.rs licenses native resources; do ln -sfn $R/runtime/$n $C/runtime/$n; done
for f in $R/tools/*; do n=$(basename $f); [ "$n" = raster-native.mjs ] && continue; ln -sfn $f $C/tools/$n; done
cp $R/tools/raster-native.mjs $C/tools/raster-native.mjs
ln -sfn $R/node_modules $C/node_modules; ln -sfn $R/package-lock.json $C/package-lock.json
# Session host (held out of the shared tree): its plugin dir plus its shared-file overrides.
H=$DSH_FACTORY/dsh-rust-port-checks/core-session-host
# A snapshot (the session-host worker edits its tree in place); its own tests are stubbed.
rm -rf $C/runtime/src/plugins/session_host $C/merged/session_host
cp -R $H/session_host_src $C/merged/session_host
for t in tests live_tests assistant_tests inbox_tests search_tests; do
  [ -f $C/merged/session_host/$t.rs ] && printf '// session-host tests are not run in the subagent check crate\n' > $C/merged/session_host/$t.rs
done
ln -sfn $C/merged/session_host $C/runtime/src/plugins/session_host
# Snapshot the overrides together with session_host_src, so both come from one moment.
rm -rf $C/merged/overrides && cp -R $H/overrides $C/merged/overrides
cd $C/merged/overrides && find runtime -type f | while read rel; do
  dir=$(dirname $rel); part=""
  for seg in $(echo $dir | tr '/' ' '); do
    part="$part/$seg"
    if [ -L "$C$part" ]; then t=$(cd "$C$part" && pwd -P); rm "$C$part"; mkdir -p "$C$part"; for e in $t/*; do ln -sfn $e "$C$part/$(basename $e)"; done; fi
  done
  ln -sfn $C/merged/overrides/$rel $C/$rel
done
# The session-host override of sqlite_sessions/buffer.rs predates the spine's split of
# recover_interrupted_turn (ask 27); merge that split into a check-crate-local copy.
DSH_FACTORY=$DSH_FACTORY python3 - <<'PY'
import os
F=os.environ['DSH_FACTORY']
src=F+'/dsh-rust-port-checks/core-session-host/overrides/runtime/src/sqlite_sessions/buffer.rs'
dst=F+'/dsh-rust-port-checks/core-subagent/merged/buffer.rs'
s=open(src).read()
old='''    pub(crate) fn recover_interrupted_turn(&self) -> WriteResult {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        if log.turn_cursor().1.is_some() {
            let closers = crate::session_fork::interrupted_turn_closers(&log.logical_events()?)?;
            self.accept(log, closers)?;
        }
        let returned = log.inbox()?.unqueued_claims(true);'''
new='''    pub(crate) fn recover_interrupted_turn(&self) -> WriteResult {
        self.close_interrupted_turn()?;
        self.restore_interrupted_claims()
    }

    pub(crate) fn close_interrupted_turn(&self) -> WriteResult {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        if log.turn_cursor().1.is_some() {
            let closers = crate::session_fork::interrupted_turn_closers(&log.logical_events()?)?;
            self.accept(log, closers)?;
        }
        Ok(())
    }

    pub(crate) fn restore_interrupted_claims(&self) -> WriteResult {
        let mut log = self.live_log.lock().unwrap();
        let log = log.as_mut().ok_or(HANDLE_CLOSED)?;
        let returned = log.inbox()?.unqueued_claims(true);'''
if old in s:
    s=s.replace(old,new)
# The spine's ask-11 append_if_len.
anchor='    pub(crate) fn name_if_untitled(&self, title: WireText)'
if 'fn append_if_len' not in s and anchor in s:
    s=s.replace(anchor,"""    pub fn append_if_len(
        &self,
        expected: usize,
        inputs: Vec<SessionEventInput>,
    ) -> Result<Option<Vec<Box<RawValue>>>, String> {
        let mut live = self.live_log.lock().unwrap();
        let log = live.as_mut().ok_or(HANDLE_CLOSED)?;
        if log.len() != expected {
            return Ok(None);
        }
        self.append_locked(log, inputs).map(Some)
    }

"""+anchor,1)
open(dst,'w').write(s)
PY
ln -sfn $C/merged/buffer.rs $C/runtime/src/sqlite_sessions/buffer.rs
# The session-host worker's session_events_tests.rs is mid-edit against its own
# session_events.rs; its tests are not this crate's to run.
printf '// session-host tests are not run in the subagent check crate\n' > $C/merged/session_events_tests.rs
ln -sfn $C/merged/session_events_tests.rs $C/runtime/src/session_events_tests.rs
# The session-host lib.rs override lags the shared lib.rs: add the shared module lines it lacks.
DSH_FACTORY=$DSH_FACTORY python3 - <<'PY'
import re, os
F=os.environ['DSH_FACTORY']
ov=open(F+'/dsh-rust-port-checks/core-session-host/overrides/runtime/src/lib.rs').read()
sh=open(F+'/dsh-rust-port/runtime/src/lib.rs').read()
have=set(re.findall(r'^\s*pub mod (\w+);', ov, re.M))
extra=[l for l in sh.splitlines() if re.match(r'^\s*pub mod (\w+);', l) and re.match(r'^\s*pub mod (\w+);', l).group(1) not in have]
open(F+'/dsh-rust-port-checks/core-subagent/merged/lib.rs','w').write(ov.rstrip('\n')+'\n'+'\n'.join(extra)+'\n')
print('lib.rs extra modules:', [re.match(r'^\s*pub mod (\w+);', l).group(1) for l in extra])
PY
ln -sfn $C/merged/lib.rs $C/runtime/src/lib.rs
