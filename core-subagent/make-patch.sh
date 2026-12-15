#!/bin/bash
# Build integrator/subagent-seams.patch from base/src (pristine shared cycle-24 runtime/src) to runtime/src.
cd "$(dirname "$0")"
out=../integrator/subagent-seams.patch
: > "$out"
for f in $(diff -rqN base/src runtime/src | awk '{print $2}' | sed 's#^base/src/##'); do
  diff -uN --label "a/runtime/src/$f" --label "b/runtime/src/$f" "base/src/$f" "runtime/src/$f" >> "$out"
done
echo "$out: $(grep -c '^+++ ' "$out") files"
(cd ../../dsh-rust-port && git apply --check -p1 "$OLDPWD/$out" && echo "git apply --check: clean")
