#!/bin/bash
# mutate.sh — apply each mutation (file|perl-expr|label), run the leaves2 tests, restore byte for byte.
export PATH=$HOME/.cargo/bin:/opt/homebrew/bin:$PATH
cd "$(dirname "$0")/../runtime" || exit 1
D=src/plugins/leaves2
out=../mut/results.txt; : > $out
while IFS=$'\t' read -r file expr label; do
  [ -z "$file" ] && continue
  f=$D/$file; cp "$f" ../mut/orig.rs
  perl -0pi -e "$expr" "$f"
  if cmp -s "$f" ../mut/orig.rs; then echo "NOT-APPLIED $label" >> $out; continue; fi
  ../../integrator/cargo-q.sh test --offline --lib leaves2 > ../mut/last.log 2>&1
  if grep -q "^test result: ok" ../mut/last.log; then r=SURVIVED; elif grep -q "^error" ../mut/last.log; then r=COMPILE-ERROR; else r=CAUGHT; fi
  echo "$r $label :: $(grep -E '^    plugins::leaves2' ../mut/last.log | head -3 | tr '\n' ' ')" >> $out
  cp ../mut/orig.rs "$f"; cmp -s "$f" ../mut/orig.rs || echo "RESTORE-FAILED $label" >> $out
done < ../mut/list.txt
echo DONE >> $out
