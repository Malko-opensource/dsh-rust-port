#!/bin/sh
# Build integrator/testfix.patch from base/src (shared at a5baaaca) vs runtime/src.
cd "$(dirname "$0")"
out=../integrator/testfix.patch; : > $out
for f in $(diff -rq base/src runtime/src | grep -v '^Only' | awk '{print $2}' | sed 's#^base/src/##'); do
  diff -uN --label a/runtime/src/$f --label b/runtime/src/$f base/src/$f runtime/src/$f >> $out
done
cd ../../dsh-rust-port && git apply --check -p1 ../dsh-rust-port-checks/integrator/testfix.patch && echo APPLY-CHECK-OK
