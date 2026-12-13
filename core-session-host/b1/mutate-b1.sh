#!/bin/sh
# Mutation check in the b1 copy: <file under runtime/src/plugins/session_host> <perl expr> <filter...>
B=$(cd "$(dirname "$0")" && pwd); f=$B/runtime/src/plugins/session_host/$1; e=$2; shift 2
cp "$f" $B/mutant.bak; perl -0pi -e "$e" "$f"
if cmp -s "$f" $B/mutant.bak; then echo "DID NOT APPLY: $e"; exit 2; fi
cd $B/runtime && ../../../integrator/cargo-q.sh test --offline --lib -- "$@" > $B/mutant.txt 2>&1; st=$?
cp $B/mutant.bak "$f"; cmp -s "$f" $B/mutant.bak || echo "RESTORE FAILED"
if grep -q 'could not compile' $B/mutant.txt; then echo "COMPILE ERROR: $e"; elif [ $st -ne 0 ]; then echo "KILLED: $e -> $(grep -E '^test .* FAILED' $B/mutant.txt | head -2 | tr '\n' ' ')"; else echo "SURVIVED: $e"; fi
