#!/bin/zsh
# Usage: mutate.sh <test file> <file> <sed expr> [vitest -t filter]: apply one mutation, run the test, restore the file.
cd /Volumes/Backup/dsh-rust-port
test=$1; file=$2; expr=$3; filter=$4
cp $file /Volumes/Backup/dsh-rust-port-checks/ui1-tmp/mutate.bak
sed -i '' "$expr" $file
if cmp -s $file /Volumes/Backup/dsh-rust-port-checks/ui1-tmp/mutate.bak; then echo "NOT APPLIED: $file $expr"; exit 1; fi
if [ -n "$filter" ]; then out=$(npx vitest run --config tools/ui-test/experimental/vitest.config.mjs $test -t "$filter" 2>&1); else out=$(npx vitest run --config tools/ui-test/experimental/vitest.config.mjs $test 2>&1); fi
cp /Volumes/Backup/dsh-rust-port-checks/ui1-tmp/mutate.bak $file
echo "$(basename $file): $(echo "$out" | grep -E '^ +Tests ' | tail -1)"
