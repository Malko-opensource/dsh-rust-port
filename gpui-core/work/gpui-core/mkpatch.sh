#!/bin/bash
# mkpatch.sh <out> <file...>: diff -uN of farm files against the shared tree, a/ b/ labels
# (/dev/null for created and deleted files), then git apply --check -p1 on shared.
set -u
C=~/factory/dsh-rust-port-checks; S=$C/../dsh-rust-port; F=$C/gpui-core
out=$(cd "$(dirname "$1")" && pwd)/$(basename "$1"); shift; : > "$out"
for f in "$@"; do
  if [ -e "$S/$f" ] && [ -e "$F/$f" ]; then diff -u --label "a/$f" --label "b/$f" "$S/$f" "$F/$f" >> "$out"
  elif [ -e "$F/$f" ]; then diff -u --label /dev/null --label "b/$f" /dev/null "$F/$f" >> "$out"
  else diff -u --label "a/$f" --label /dev/null "$S/$f" /dev/null >> "$out"; fi
done
(cd "$S" && git apply --check -p1 "$out" && echo "APPLY-OK $(grep -c '^+++ ' "$out") files")
