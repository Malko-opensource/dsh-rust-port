#!/bin/bash
# Build integrator/ci-verify.patch: diff -uN of every farm file that differs from the shared tree, a/ b/ labels.
S=$HOME/factory/dsh-rust-port; F=$HOME/factory/dsh-rust-port-checks/wincheck2
out=$HOME/factory/dsh-rust-port-checks/integrator/ci-verify.patch; : > "$out"
cd "$S"
files=$(for d in runtime desktop-core desktop desktop-gpui tools .github; do diff -rq --exclude target --exclude node_modules --exclude dist --exclude gen "$d" "$F/$d"; done | sed -n 's/^Files \([^ ]*\) and .* differ$/\1/p' | sort)
for f in $files; do diff -uN --label "a/$f" --label "b/$f" "$S/$f" "$F/$f" >> "$out"; done
git apply --check -p1 "$out" && echo "apply --check OK: $(grep -c '^+++ ' "$out") files, $(wc -l < "$out") lines"
