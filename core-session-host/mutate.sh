#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Mutation check: apply one literal replacement to a session_host source file,
# run the named tests through cargo-q, report whether they failed, then restore.
# Usage: mutate.sh <file relative to session_host_src> <perl s/// expr> <test filter...>
C=$DSH_FACTORY/dsh-rust-port-checks/core-session-host
# <file> is relative to session_host_src, or to core-session-host when it starts with overrides/.
case $1 in overrides/*) file=$C/$1;; *) file=$C/session_host_src/$1;; esac; expr=$2; shift 2
cp "$file" "$C/work/mutant.bak"
perl -0pi -e "$expr" "$file"
if cmp -s "$file" "$C/work/mutant.bak"; then echo "MUTATION DID NOT APPLY: $expr"; exit 2; fi
cd $C/runtime && $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib -- "$@" > $C/work/mutant.txt 2>&1
status=$?
cp "$C/work/mutant.bak" "$file"
if grep -q 'could not compile' $C/work/mutant.txt; then echo "COMPILE ERROR (mutant not viable): $expr"; exit 3; fi
if [ $status -ne 0 ]; then echo "KILLED: $expr -> $(grep -E '^test .* FAILED' $C/work/mutant.txt | head -3 | tr '\n' ' ')"; else echo "SURVIVED: $expr"; fi
