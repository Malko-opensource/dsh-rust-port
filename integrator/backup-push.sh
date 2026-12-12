#!/bin/bash
# Push the end-of-cycle state of all four private backup repos (user request 2026-12-12:
# "작업이 한 사이클이 끝나면 원격에 푸시해둬").
#   1. <parent>/dsh-rust-port           -> Malko-opensource/dsh-rust-port (branch port/2026-12-12)
#   2. <parent>/dsh-rust-port-checks    -> Malko-opensource/dsh-rust-port, branch checks (merged 2026-12-13)
#   3. <parent>/software-factory        -> Malko-opensource/software-factory (main)
#   (<parent> is the folder holding all three side by side; found from this script's location)
#   4. ~/dsh-fork (another session's tree)     -> Malko-opensource/imfacto-atlas-harness (imfacto-main),
#      as a snapshot commit built from a temporary index, so that tree's index/branch stay untouched.
# Usage: backup-push.sh "<one-line cycle summary>"
set -u
P=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
MSG=${1:-"End-of-cycle backup"}
STAMP=$(date '+%Y-%m-%d %H:%M')
NAME=$(git -C "$P/dsh-rust-port" config user.name)
MAIL=$(git -C "$P/dsh-rust-port" config user.email)
TRAILER="Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
SECRETS='sk-[A-Za-z0-9]{32,}|ghp_[A-Za-z0-9]{30,}|gho_[A-Za-z0-9]{30,}|github_pat_[A-Za-z0-9_]{20,}|AKIA[0-9A-Z]{16}|-----BEGIN [A-Z ]*PRIVATE KEY-----|xox[baprs]-[A-Za-z0-9-]{10,}|AIza[0-9A-Za-z_-]{35}'
# Known test fixtures that look like keys.
ALLOW='sk-abcdefghijklmnop1234|sk-1234567890abcdefghijklmnopqrstuvwxyz'
fail=0

scan() { # $1 = repo dir; scans the staged diff (or $2 = index file)
  local hits
  hits=$(cd "$1" && GIT_INDEX_FILE=${2:-$(git rev-parse --git-path index)} git diff --cached --name-only -z --diff-filter=AM HEAD 2>/dev/null \
    | xargs -0 grep -nIoE "$SECRETS" 2>/dev/null | grep -vE "$ALLOW" | head -5)
  if [ -n "$hits" ]; then echo "SECRET-LIKE TEXT in $1 — not pushed:"; echo "$hits"; return 1; fi
}

commit_push() { # $1 dir, $2 branch
  local d=$1 b=$2
  cd "$d" || { echo "missing $d"; fail=1; return; }
  [ "$(git branch --show-current)" = "$b" ] || { echo "$d is on $(git branch --show-current), expected $b — skipped"; fail=1; return; }
  git add -A || { echo "$d: git add failed — not committed"; fail=1; return; }
  if git diff --cached --quiet; then echo "$d: nothing new"; else
    scan "$d" || { git reset -q; fail=1; return; }
    git -c user.name="$NAME" -c user.email="$MAIL" commit -q -m "Cycle backup $STAMP: $MSG" -m "$TRAILER" || { fail=1; return; }
  fi
  git push -q origin "$b" 2>&1 | tail -2
  echo "$d -> $(git rev-parse --short HEAD)"
}

commit_push "$P/dsh-rust-port" port/2026-12-12
commit_push "$P/dsh-rust-port-checks" checks
commit_push "$P/software-factory" main

# 4. fork snapshot (do not touch the other session's index or branch)
F=$HOME/dsh-fork
if [ -d "$F/.git" ]; then
  cd "$F"
  T=$(mktemp "${TMPDIR:-/tmp}/fork-index.XXXXXX"); rm -f "$T"
  GIT_INDEX_FILE=$T git add -A
  tree=$(GIT_INDEX_FILE=$T git write-tree)
  hits=$(GIT_INDEX_FILE=$T git ls-files -z | xargs -0 grep -nIoE "$SECRETS" 2>/dev/null | grep -vE "$ALLOW" | head -5)
  rm -f "$T"
  if [ -n "$hits" ]; then echo "SECRET-LIKE TEXT in $F — not pushed:"; echo "$hits"; fail=1; else
    REMOTE=https://github.com/Malko-opensource/imfacto-atlas-harness.git
    git fetch -q "$REMOTE" imfacto-main 2>/dev/null
    parent=$(git rev-parse -q --verify FETCH_HEAD 2>/dev/null)
    if [ -n "$parent" ] && [ "$(git rev-parse "${parent}^{tree}")" = "$tree" ]; then echo "$F: nothing new"; else
      pargs=(); [ -n "$parent" ] && pargs=(-p "$parent")
      c=$(git -c user.name="$NAME" -c user.email="$MAIL" commit-tree "$tree" "${pargs[@]}" -m "Working-tree snapshot $STAMP: $MSG" -m "Taken from ~/dsh-fork (imfacto-main) without touching its index or branch." -m "$TRAILER")
      git push -q "$REMOTE" "${c}:refs/heads/imfacto-main" 2>&1 | tail -2
      echo "$F -> ${c:0:8}"
    fi
  fi
fi
exit $fail
