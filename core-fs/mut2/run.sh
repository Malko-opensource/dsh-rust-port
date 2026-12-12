#!/bin/sh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
C=$DSH_FACTORY/dsh-rust-port-checks/core-fs
python3 $C/mut2/apply.py apply || { python3 $C/mut2/apply.py restore; exit 1; }
cd $C/runtime && PATH=/opt/homebrew/bin:$PATH CARGO_TARGET_DIR=$C/target DSH_FS_TEST_TMP=$C DSH_TEST_RG=$DSH_FACTORY/dsh-rust-port-checks/original-841f76d/node_modules/.pnpm/@vscode+ripgrep-darwin-arm64@1.18.0/node_modules/@vscode/ripgrep-darwin-arm64/bin/rg $DSH_FACTORY/dsh-rust-port-checks/integrator/cargo-q.sh test --offline --lib -- plugins::fs > $C/mut2.log 2>&1
echo exit $?
python3 $C/mut2/apply.py restore
for f in $C/mut2/backup/*; do cmp $f $DSH_FACTORY/dsh-rust-port/runtime/src/plugins/fs/$(basename $f) && echo restored $(basename $f); done
