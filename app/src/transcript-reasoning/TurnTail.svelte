<!-- Port of TurnTailNodeView (packages/client/ui-chat/src/client/chat/TurnTailNodeView.tsx:27-80): one completed
     Turn's tail. It renders the `conversation.chat.turnTail` list and, for a closing assistant reply, the message
     actions (copy, the `conversation.chat.assistant-actions` list addressed by the closing message id, branch, the
     end clock). `data` is the turn-tail node data (transcript-feedback/turn-tail.js tailData shape) and `turn` the
     node's TurnLocation, the extension chain's owner `turn` (contract/slots.ts:60-64). Without
     `renderSlot` (no Chat node host) both lists are empty. The product has no fork service or `access` hook, so
     the branch action is absent unless `forkAt` and `useAccess` are supplied; the detailed usage panel is absent
     unless `usePerformanceUsage` reads 'detailed' and a `usagePanel` snippet is supplied. -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import {MessageIconActions} from '../transcript-actions/index.js';
  import {assistantText} from '../client-modules/packages/client/ui-chat/src/client/chat/turn-assistant.js';
  import css from '../ported/packages/client/ui-chat/src/client/chat/TurnTailNodeView.module.css';

  let {data, turn, endsWithResponse = false, hasLaterChatNode = false, openFile, forkAt, useAccess,
    usePerformanceUsage, usagePanel, renderSlot, t} = $props();
  const detailed = $derived(usePerformanceUsage?.(mode => mode) === 'detailed');
  const forkAllowed = $derived(useAccess?.('session/fork') ?? false);
  const closing = $derived(data.closing);
  const owner = $derived({turn, seq:closing?.finalNode.seq ?? data.seq, openFile});
  const messageId = $derived(closing?.finalNode.messageId);
</script>
{#snippet tail()}{#if renderSlot}<ForwardSlot request={renderSlot('conversation.chat.turnTail', owner)} />{/if}{/snippet}
{#snippet assistantActions()}<ForwardSlot request={renderSlot('conversation.chat.assistant-actions', {messageId})} />{/snippet}
{#snippet usage()}{@render usagePanel(data.tokenUsage)}{/snippet}
{#if turn !== undefined}{#if closing === null}{#if renderSlot}<div class={css.root} data-turn-tail={data.turn}>{@render tail()}</div>{/if}{:else}<div
  class={css.root} data-turn-tail={data.turn} data-actions-reveal={endsWithResponse ? 'always' : 'hover'}>{@render tail()}<MessageIconActions
  text={assistantText(closing.blocks)} time={closing.time} clock="end" onBranch={forkAllowed && forkAt ? () => { forkAt(data.seq); } : undefined}
  branchUnavailable={data.branchUnavailable || hasLaterChatNode} className={css.actions}
  extraActions={messageId === undefined || !renderSlot ? null : assistantActions}
  usageAction={detailed && data.tokenUsage !== undefined && usagePanel ? usage : null} {t} /></div>{/if}{/if}
