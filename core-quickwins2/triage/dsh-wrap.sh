#!/bin/bash
# Debug wrapper: runs the port dsh, keeps its stderr and a copy of the scenario's .dsh home.
T=$HOME/factory/dsh-rust-port-checks/core-quickwins2/triage/homes
n=$(basename "$PWD")-$$
"${DSH_WRAP_EXE:-$HOME/dsh-build/core-quickwins2/dsh-before}" "$@" 2> >(tee "$T/$n.stderr" >&2)
rc=$?
[ -d "$PWD/.dsh" ] && cp -R "$PWD/.dsh" "$T/$n.dsh" 2>/dev/null
echo "cwd=$PWD args=$* rc=$rc" > "$T/$n.info"
exit $rc
