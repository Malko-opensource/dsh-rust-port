#!/bin/zsh
DSH_FACTORY=$(cd "$(dirname "$0")/../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
# Usage: mutate.sh <test file> <file> <sed expr> [vitest -t filter]: apply one mutation, run the test, restore the file.
cd $DSH_FACTORY/dsh-rust-port
test=$1; file=$2; expr=$3; filter=$4
cp $file $DSH_FACTORY/dsh-rust-port-checks/ui1-tmp/mutate.bak
sed -i '' "$expr" $file
if cmp -s $file $DSH_FACTORY/dsh-rust-port-checks/ui1-tmp/mutate.bak; then echo "NOT APPLIED: $file $expr"; exit 1; fi
if [ -n "$filter" ]; then out=$(npx vitest run --config tools/ui-test/experimental/vitest.config.mjs $test -t "$filter" 2>&1); else out=$(npx vitest run --config tools/ui-test/experimental/vitest.config.mjs $test 2>&1); fi
cp $DSH_FACTORY/dsh-rust-port-checks/ui1-tmp/mutate.bak $file
echo "$(basename $file): $(echo "$out" | grep -E '^ +Tests ' | tail -1)"
