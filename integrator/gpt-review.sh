#!/bin/bash
# gpt-review.sh <name> [extra codex exec args] — read-only GPT review of reviews/<name>.prompt into reviews/<name>.out.
# Replaces grok-review.sh on the new Mac (Grok is not used there). Runs the Codex CLI (`codex exec`) with
# gpt-6-sol at low reasoning effort in a read-only sandbox, from the product repo (dsh-rust-port).
# reviews/<name>.out holds the final review message and a last "EXIT <code>" line; the full run log is in reviews/<name>.log.
# Override the model or effort with GPT_REVIEW_MODEL / GPT_REVIEW_EFFORT.
D=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
n="$1"; shift
[ -f "$D/reviews/$n.prompt" ] || { echo "no such prompt: reviews/$n.prompt" >&2; exit 2; }
cd "$D/../../dsh-rust-port"
codex exec --skip-git-repo-check --sandbox read-only \
  -m "${GPT_REVIEW_MODEL:-gpt-6-sol}" -c model_reasoning_effort="${GPT_REVIEW_EFFORT:-low}" \
  -o "$D/reviews/$n.out" "$@" - < "$D/reviews/$n.prompt" > "$D/reviews/$n.log" 2>&1
rc=$?
printf '\nEXIT %s\n' "$rc" >> "$D/reviews/$n.out"
tail -1 "$D/reviews/$n.out"
