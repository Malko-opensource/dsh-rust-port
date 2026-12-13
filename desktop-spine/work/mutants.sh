#!/bin/bash
# Apply one mutant at a time to desktop_root.rs, build, run the desktop_root tests, restore.
cd "$(dirname "$0")/../runtime"
export PATH=$HOME/.cargo/bin:$PATH
F=src/desktop_root.rs; cp $F ../work/desktop_root.rs.orig
run() { # name old new
  python3 - "$F" "$2" "$3" <<'PY'
import sys; p,old,new=sys.argv[1:]; s=open(p).read(); assert s.count(old)==1, old; open(p,'w').write(s.replace(old,new))
PY
  ~/factory/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib --no-run >/dev/null 2>&1 || { echo "$1: BUILD FAILED"; cp ../work/desktop_root.rs.orig $F; return; }
  B=$(ls -t target/debug/deps/ported_runtime-* | grep -v "\.d$" | head -1)
  if perl -e 'alarm 120; exec @ARGV' $B desktop_root --test-threads 2 >/dev/null 2>&1; then echo "$1: SURVIVED"; else echo "$1: caught"; fi
  cp ../work/desktop_root.rs.orig $F
}
run M1-no-shared-persistence 'if name == SharedPersistence::NAME {' 'if name == "" {'
run M2-no-shell-refusal 'name.starts_with("@deepseek-ai/dsh-client-") || SHELL_SERVED.contains(&name)' 'false'
run M3-no-attach 'let effects = host.attach_spine(&self.ctx)?;' 'let effects: Vec<Effect> = Vec::new();'
run M4-no-dispose 'self.ctx.dispose_all().await;' '{}'
run M5-no-recomposer 'ctx.provide(RECOMPOSER_SERVICE, Arc::new(RecomposerService(Arc::new(recomposer))), None)?;' 'drop(recomposer);'
run M6-profile-name '"name": "desktop",' '"name": "sdk",'
cmp $F ../work/desktop_root.rs.orig && echo restored-ok
