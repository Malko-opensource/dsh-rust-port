#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Private farm of the runtime crate for the terminal family (worker C).
#   farm.sh snapshot  pin a fresh copy of the shared runtime/src (my files kept), link the rest of the crate
#   farm.sh diff      my files against the shared tree
#   farm.sh out       copy my files back and add their registration lines (only after they compile here)
set -e
C=$DSH_FACTORY/dsh-rust-port-checks/expC-term; R=$DSH_FACTORY/dsh-rust-port/runtime
MINE="src/plugins/subprocess_terminal.rs src/plugins/subprocess_terminal_windows.rs src/plugins/terminal src/plugins/terminal_controller src/experimental/tool_terminal src/experimental/terminal_panel"
case "$1" in
  snapshot)
    mkdir -p $C/runtime/src
    EX=""; for m in $MINE; do EX="$EX --exclude=/${m#src/}"; done
    # mod.rs files carry my registration lines: re-add them after the copy.
    rsync -a --delete $EX $R/src/ $C/runtime/src/
    for e in $R/*; do n=$(basename $e); case $n in src|target|Cargo.toml|Cargo.lock) continue;; esac; ln -sfn $e $C/runtime/$n; done
    cp $R/Cargo.toml $R/Cargo.lock $C/runtime/
    for e in $DSH_FACTORY/dsh-rust-port/*; do n=$(basename $e); case $n in runtime|desktop|tools) continue;; esac; ln -sfn $e $C/$n; done; mkdir -p $C/tools; for e in $DSH_FACTORY/dsh-rust-port/tools/*; do ln -sfn $e $C/tools/; done; rm -f $C/tools/raster-native.mjs; cp $DSH_FACTORY/dsh-rust-port/tools/raster-native.mjs $C/tools/
    perl -0pi -e 's/("Win32_System_Console", )?"Win32_System_Threading"/"Win32_System_Console", "Win32_System_Threading"/' $C/runtime/Cargo.toml
    grep -q test-util $C/runtime/Cargo.toml || perl -0pi -e 's/\[dev-dependencies\]\n/[dev-dependencies]\ntokio = { version = "1.54.1", features = ["test-util"] }\n/' $C/runtime/Cargo.toml
    $0 register $C/runtime/src ;;
  register)
    S=$2
    python3 $C/register.py $S/plugins/mod.rs subprocess_terminal terminal terminal_controller
    python3 $C/register.py $S/experimental/mod.rs terminal_panel ;;
  diff) for m in $MINE; do diff -rq $R/$m $C/runtime/$m 2>&1 || true; done ;;
  out)
    for m in $MINE; do if [ -d $C/runtime/$m ]; then rsync -a $C/runtime/$m/ $R/$m/; else cp -p $C/runtime/$m $R/$m; fi; done
    : registration lines go to the integrator, never into the shared mod.rs ;;
  *) echo "usage: farm.sh snapshot|diff|out" >&2; exit 2 ;;
esac
