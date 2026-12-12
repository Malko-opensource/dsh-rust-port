#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Private copies of the shared files the check crate mounts (src/lib.rs points at shared/, never at the shared tree).
#   sync.sh in    copy the shared tree's current files into shared/ (overwrites private edits: run `diff` first)
#   sync.sh diff  what differs between shared/ and the shared tree
#   sync.sh out   copy this worker's experimental modules back, only after `cargo-q.sh test` passed here
set -e
R=$DSH_FACTORY/dsh-rust-port/runtime/src
C=$DSH_FACTORY/dsh-rust-port-checks/exp-host-check/shared
SUPPORT="scalar_ops.rs js_text.rs npm_semver.rs profile_contracts.rs scalar_pattern.rs"
MODULES="environment environment_local environment_ssh environment_ssh_config forge forge_github forge_gitlab forge_session webhook_github webhook worktree hook_protocol hooks_claude_code hooks_codex llm_mock skill_badge"
case "$1" in
  in)
    mkdir -p $C/experimental
    for f in $SUPPORT; do cp -p $R/$f $C/$f; done
    for m in $MODULES; do rsync -a --delete $R/experimental/$m/ $C/experimental/$m/; done ;;
  diff)
    for f in $SUPPORT; do diff -q $R/$f $C/$f || true; done
    for m in $MODULES; do diff -rq $R/experimental/$m $C/experimental/$m || true; done ;;
  out)
    for m in $MODULES; do rsync -a $C/experimental/$m/ $R/experimental/$m/; done ;;
  *) echo "usage: sync.sh in|diff|out" >&2; exit 2 ;;
esac
