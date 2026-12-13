#!/bin/bash
# Build integrator/llm.patch (-p1 against ~/factory/dsh-rust-port) from this check crate.
set -e
C=$(cd "$(dirname "$0")" && pwd)
S="$C/../../dsh-rust-port"
OUT="$C/../integrator/llm.patch"
: > "$OUT"
cd "$C/runtime/src"
for f in plugins/mod.rs deepseek_messages.rs deepseek_messages/anonymous_id.rs deepseek_messages/serialize.rs; do
  diff -u --label "a/runtime/src/$f" --label "b/runtime/src/$f" "$S/runtime/src/$f" "$f" >> "$OUT" || true
done
for f in $(find plugins/llm_deepseek -type f | sort); do
  if [ -e "$S/runtime/src/$f" ]; then
    diff -u --label "a/runtime/src/$f" --label "b/runtime/src/$f" "$S/runtime/src/$f" "$f" >> "$OUT" || true
  else
    diff -uN --label /dev/null --label "b/runtime/src/$f" /dev/null "$f" >> "$OUT" || true
  fi
done
cd "$S" && git apply --check -p1 "$OUT" && echo "git apply --check: clean ($(grep -c '^+++ ' "$OUT") files)"
