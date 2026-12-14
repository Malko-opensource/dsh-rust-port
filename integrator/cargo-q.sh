#!/bin/bash
# cargo-q.sh — run cargo through a machine-wide queue (integrator tool).
# This Mac has 10 cores and 16 GB of RAM. Each worker builds the large
# ported_runtime crate on its own, and several of those builds at once
# exhaust memory and swap. This script lets only SLOTS cargo commands run
# at the same time; the others wait for a free slot.
# Usage: <dsh-rust-port-checks>/integrator/cargo-q.sh <cargo args...>
#   (run it from the same directory you would run cargo from)
# Paths: the queue lives next to this script; the build cache lives under $HOME/dsh-build.
D=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
SLOTS=${CARGO_Q_SLOTS:-2}
# Smaller dev builds (2026-12-12, user approved): line tables only — backtraces keep file:line,
# but full DWARF (most of the target size and link time) is dropped. A directory (or an ancestor)
# holding a `.keep-debuginfo` file opts out, e.g. while a script there hard-codes a test-binary hash.
keep_debug=""; d="$PWD"; while [ "$d" != "/" ]; do [ -e "$d/.keep-debuginfo" ] && keep_debug=1 && break; d=$(dirname "$d"); done
if [ -z "$keep_debug" ] && [ -z "${CARGO_PROFILE_DEV_DEBUG+x}" ]; then export CARGO_PROFILE_DEV_DEBUG=line-tables-only; fi
# Third-party dependencies get no debuginfo at all (they're rebuilt identically by every worker).
deps_cfg=(); if [ -z "$keep_debug" ]; then deps_cfg=(--config 'profile.dev.package."*".debug=false'); fi
# Sweep idle build caches in the background: at most once per 30 min, or once per 10 min when the
# SSD is low. (2026-12-14: the old trigger fired only under 20 GB free, which never happens on a
# large disk, so ~/dsh-build grew to 340 GB.)
free_g=$(df -g "$HOME" 2>/dev/null | awk 'NR==2{print $4}')
mkdir -p "$HOME/dsh-build"
stamp=$HOME/dsh-build/.last-sweep
sweep_every=30; [ -n "$free_g" ] && [ "$free_g" -lt 20 ] && sweep_every=10
if [ -z "$(find "$stamp" -newermt "-$sweep_every minutes" 2>/dev/null)" ]; then touch "$stamp"; ("$D/ssd-sweep.sh" >/dev/null 2>&1 &); fi
# sccache (2026-12-12, user approved): one shared compile cache on the internal SSD, so the
# third-party dependencies every worker builds identically are compiled once. Incremental crates
# (our own) pass through uncached. Same `.keep-debuginfo` opt-out keeps a directory's builds unchanged.
if [ -z "$keep_debug" ] && [ -z "${RUSTC_WRAPPER+x}" ] && [ -x /opt/homebrew/bin/sccache ]; then
  export SCCACHE_DIR=$HOME/dsh-build/sccache SCCACHE_CACHE_SIZE=25G SCCACHE_IDLE_TIMEOUT=0
  # Only use the wrapper when its server answers (a server mid-restart made rustc -vV fail).
  if /opt/homebrew/bin/sccache --show-stats >/dev/null 2>&1; then export RUSTC_WRAPPER=/opt/homebrew/bin/sccache; fi
fi
QDIR=$D/cargo-queue
mkdir -p "$QDIR"
slot=""
waited=0
# First come, first served: waiters take a ticket; only the oldest live ticket may take a slot.
TDIR="$QDIR/tickets"; mkdir -p "$TDIR"
ticket="$TDIR/$(perl -MTime::HiRes=time -e 'printf "%017.6f", time')-$$"
echo "$PWD cargo $*" > "$ticket"
trap 'rm -f "$ticket"' EXIT
trap 'rm -f "$ticket"; exit 143' INT TERM  # without exit, bash keeps looping after a kill
while [ -z "$slot" ]; do
  for t in "$TDIR"/*; do
    tp=${t##*-}
    [ -e "$t" ] && ! kill -0 "$tp" 2>/dev/null && rm -f "$t"
  done
  head=$(ls "$TDIR" 2>/dev/null | sort | head -1)
  if [ "$TDIR/$head" = "$ticket" ]; then
  for i in $(seq 1 "$SLOTS"); do
    d="$QDIR/slot-$i"
    if mkdir "$d" 2>/dev/null; then
      echo $$ > "$d/pid"; echo "$PWD cargo $*" > "$d/cmd"; slot="$d"; break
    fi
    # A slot whose owner process is gone is stale: free it.
    owner=$(cat "$d/pid" 2>/dev/null)
    if [ -n "$owner" ] && ! kill -0 "$owner" 2>/dev/null; then
      rm -rf "$d"
    fi
  done
  fi
  if [ -z "$slot" ]; then
    if [ $((waited % 60)) -eq 0 ]; then
      echo "cargo-q: waiting for a build slot (${waited}s)" >&2
    fi
    sleep 5; waited=$((waited + 5))
  fi
done
rm -f "$ticket"
trap 'rm -rf "$slot"' EXIT INT TERM
cargo "${deps_cfg[@]}" "$@"
