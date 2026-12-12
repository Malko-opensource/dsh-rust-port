#!/bin/zsh
DSH_FACTORY=$(cd "$(dirname "$0")/../../.." && pwd -P)  # parent folder of dsh-rust-port and dsh-rust-port-checks
M=$DSH_FACTORY/dsh-rust-port-checks/ui2-core/mut; P=$DSH_FACTORY/dsh-rust-port/app/src/composer; T=tools/ui-test/experimental
export MUTCONFIG=$DSH_FACTORY/dsh-rust-port-checks/ui2-core/runner/vitest.slow.mjs
echo "gate: $(python3 $M/run.py $P/SessionComposer.svelte 'const canAttach = $derived(!uploadDenied' 'const canAttach = $derived(canUpload && !uploadDenied' $T/ui2-core-drafts.test.js 'without the upload service' $M/SessionComposer.svelte.ref3 | tr '\n' ' ')"
echo "atomic: $(python3 $M/run.py $P/conversation-session.js '          for (const id of ids) draft.remove(id);\n' '' $T/ui2-core-claims.test.js 'mixed drop' $M/conversation-session.js.ref3 | tr '\n' ' ')"
echo "blank: $(python3 $M/run.py $P/conversation-session.js 'const blank = facts?.blank ?? state.blank;' 'const blank = state.blank;' $T/ui2-core-claims.test.js 'blank fact' $M/conversation-session.js.ref3 | tr '\n' ' ')"
echo "host-model: $(python3 $M/run.py $P/conversation-session.js 'const selection = local?.next ?? host?.next ?? host?.lastUsed ?? local?.lastUsed;' 'const selection = local?.next ?? local?.lastUsed;' $T/ui2-core-claims.test.js 'blank fact' $M/conversation-session.js.ref3 | tr '\n' ' ')"
