#!/bin/bash
# Debug wrapper: runs the port dsh with backtraces, keeps its stderr and a copy of the scenario's .dsh home.
T=$HOME/factory/dsh-rust-port-checks/core-quickwins/triage
n=$(basename "$PWD")-$$
RUST_BACKTRACE=1 "${DSH_WRAP_EXE:-$HOME/dsh-build/core-quickwins/dsh-wip}" "$@" 2> >(tee "$T/logs2/$n.stderr" >&2)
rc=$?
[ -d "$PWD/.dsh" ] && cp -R "$PWD/.dsh" "$T/homes/$n.dsh" 2>/dev/null
exit $rc
