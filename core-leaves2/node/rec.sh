#!/bin/bash
# rec.sh [file-filter] — run the recording specs in this folder against the original (vitest from original-841f76d).
cd "$(dirname "$0")/../../original-841f76d" && export PATH=/opt/homebrew/bin:$PATH
perl -e 'alarm 200; exec @ARGV' npx vitest run --config ../core-leaves2/node/vitest.config.ts --silent=false --reporter=verbose "$@" 2>&1 | grep -E "REC|✓|×|FAIL|Error" | head -60
