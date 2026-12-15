import ts from 'typescript';
import { createHash } from 'node:crypto';

export const quotaNoticeSource = 'packages/client/ui-chat/src/client/apply.ts';
export const quotaNoticeTarget = 'app/src/transcript-feedback/quota-event.js';
export const quotaHostSource = 'packages/client/ui-chat/src/client/chat/QuotaNoticeHost.tsx';
export const quotaHostTarget = 'app/src/transcript-feedback/QuotaNoticeHost.svelte';

export function quotaNoticeEvent(source) {
  const tree = ts.createSourceFile(quotaNoticeSource, source.toString(), ts.ScriptTarget.Latest, true);
  const loops = [];
  function walk(node) {
    if (ts.isForOfStatement(node) && node.expression.getText(tree) === 'change.entries'
        && node.statement.getText(tree).includes('quotaNotice.set(')) loops.push(node);
    ts.forEachChild(node, walk);
  }
  walk(tree);
  const [loop] = loops;
  if (tree.parseDiagnostics.length || loops.length !== 1 || !ts.isBlock(loop.statement)) {
    throw Error('Missing original live quota publication');
  }
  const [gate, binding, holds, publish] = loop.statement.statements;
  const print = ts.createPrinter({ removeComments: true });
  const text = node => print.printNode(ts.EmitHint.Unspecified, node, tree);
  const quota = (node, pattern) => {
    const match = node && text(node).match(pattern);
    if (!match) throw Error('Original live quota publication changed');
    return match;
  };
  quota(loop.initializer, /^const \{ event \}$/);
  const [, type, kind] = quota(gate,
    /^if \(event.type !== '([^']+)' \|\| event.data.reason.kind !== '([^']+)'\)\s*continue;$/);
  quota(binding, /^const \{ code \} = event.data.reason.error;$/);
  const [, anonymous, account] = quota(holds,
    /^if \(quotaNoticeHolds.size > 0 \|\| \(code !== '([^']+)' && code !== '([^']+)'\)\)\s*continue;$/);
  quota(publish, /^quotaNotice.set\(\{ code, seq: \+\+quotaNoticeSeq \}\);$/);
  if (loop.statement.statements.length !== 4) throw Error('Original live quota loop has other effects');
  return `// Generated from the pinned Chat live quota event filter.
export function quotaEventCode(event) {
  const reason = event?.data?.reason;
  if (event?.type !== ${JSON.stringify(type)} || reason?.kind !== ${JSON.stringify(kind)}) return undefined;
  const code = reason.error?.code;
  return code === ${JSON.stringify(anonymous)} || code === ${JSON.stringify(account)} ? code : undefined;
}
`;
}

export function quotaNoticeHost(source) {
  const tree = ts.createSourceFile(quotaHostSource, source.toString(), ts.ScriptTarget.Latest, true, ts.ScriptKind.TSX);
  const functions = tree.statements.filter(ts.isFunctionDeclaration);
  if (tree.parseDiagnostics.length || functions.length !== 1 || tree.statements.some(node =>
    !ts.isImportDeclaration(node) && !ts.isFunctionDeclaration(node))) throw Error('Unsupported quota host module');
  const print = ts.createPrinter({ removeComments: true, newLine: ts.NewLineKind.LineFeed });
  const digest = createHash('sha256').update(print.printNode(ts.EmitHint.Unspecified, functions[0], tree)).digest('hex');
  if (digest !== 'cdc5d7a93111b5ac1ddd1699e64bd00fcfb54466132626d5726b1ea07b856b58') {
    throw Error('Original quota host changed');
  }
  return `<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import Toast from '../primitives/Toast.svelte';
  import { IconWarningOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';

  let { useNotice, dismissNotice, keepNoticeOpen, renderSlotChain, t } = $props();
  const notice = $derived(useNotice(current => current));
</script>

{#if notice !== null}
  {#key notice.seq}
    {@const message = t('message.failure.quota')}
    <ForwardSlot request={renderSlotChain('shell.quota-notice', {
      code: notice.code, message, dismiss: dismissNotice, keepOpen: keepNoticeOpen,
    })}>
      {#snippet fallback()}
        {#snippet icon()}<IconWarningOutlineRegular size={18} />{/snippet}
        <Toast text={message} {icon} onDone={dismissNotice} />
      {/snippet}
    </ForwardSlot>
  {/key}
{/if}
`;
}
