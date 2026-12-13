<!-- Port of SubCallList (packages/client/ui-tool/src/client/tool/ToolCallTree.tsx:76-128): a call's sub-call rows.
     Above the limit, the list mounts only its first SUB_CALL_LIST_INITIAL sub-calls followed by an omission row; each
     activation of that row doubles the listed count, up to every sub-call. The listed count is local state, so
     remounting the list returns to the initial count. -->
<script>
  import DisclosureRow from '../../primitives/DisclosureRow.svelte';
  import {IconEllipsisOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import ToolCallBranch from './ToolCallBranch.svelte';
  import {SUB_CALL_LIST_INITIAL, SUB_CALL_LIST_LIMIT} from './call-phase.js';
  import css from '../../ported/packages/client/ui-tool/src/client/tool/ToolCallTree.module.css';
  let {subCalls, t, ...branch} = $props();
  let limit = $state(SUB_CALL_LIST_INITIAL);
  const listed = $derived(subCalls.length > SUB_CALL_LIST_LIMIT ? subCalls.slice(0, limit) : subCalls);
  const omitted = $derived(subCalls.length - listed.length);
  const reveal = () => { limit = limit * 2; };
  const revealFromKeyboard = event => {
    if (event.key !== 'Enter' && event.key !== ' ') return;
    event.preventDefault();
    reveal();
  };
  /** The omission row reveals sub-calls through its own button; its row is not a disclosure. */
  function noToggle() {}
</script>
{#snippet omissionIcon()}<IconEllipsisOutlineRegular size={14} />{/snippet}
<div class={css.rows} data-subcalls="true">{#each listed as child (child.callId)}<ToolCallBranch {...branch} block={child} {t} />{/each}{#if omitted > 0}<div
  class={css.omission} data-subcalls-omitted={omitted} role="button" tabindex="0" onclick={reveal} onkeydown={revealFromKeyboard}><DisclosureRow
  icon={omissionIcon} title={t('row.subCallsOmitted', {count:omitted})} open={false} expandable={false} onToggle={noToggle} /></div>{/if}</div>
