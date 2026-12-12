#!/bin/bash
# grok-review.sh <name> — read-only Grok review of reviews/<name>.prompt into reviews/<name>.out,
# through the installed grok-build Claude Code plugin's bridge (`run`: --sandbox read-only, --always-approve).
# The plugin's review/critique commands are not used: they only review git diffs and pass --agent explore,
# which grok 2.0.15's background service rejects.
D=/Volumes/Backup/dsh-rust-port-checks/integrator
BRIDGE=$(ls -d "$HOME"/.claude/plugins/cache/xai-grok-build/grok-build/*/scripts/grok-bridge.mjs | sort -V | tail -1)
n="$1"; shift
cd /Volumes/Backup/dsh-rust-port
GROK_AGENT_HOST_READY_TIMEOUT_SECS=600 node "$BRIDGE" run --fresh --effort high "$@" "$(cat "$D/reviews/$n.prompt")" > "$D/reviews/$n.out" 2>&1
echo "EXIT $?" >> "$D/reviews/$n.out"
tail -2 "$D/reviews/$n.out" | head -1
