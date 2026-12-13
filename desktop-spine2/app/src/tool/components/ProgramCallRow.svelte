<!-- Port of ProgramCallRow (packages/client/ui-tool/src/client/tool/components/ProgramCallRow.tsx): the row that names a
     program call by its description and discloses its nested rows. The count of dispatched sub-calls follows the
     description; a failed or interrupted call shows that state there instead, and an Auto-denied call the denial. An
     Auto-denied call and a call whose description has not arrived show the generic tool title. Preparation has no
     disclosure. `children` (the program source row and the sub-call rows) mounts only while the row is open. -->
<script>
  import clsx from 'clsx';
  import DisclosureRow from '../../primitives/DisclosureRow.svelte';
  import TextShimmer from '../../primitives/TextShimmer.svelte';
  import {IconHubOutlineRegular} from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {localizeAutoReviewDenial} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/auto-review-denial.js';
  import {toolRowModel} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  import {stateStatus} from './ToolRow.svelte';
  import rowCss from '../../ported/packages/client/ui-tool/src/client/tool/components/ToolRow.module.css';
  import css from '../../ported/packages/client/ui-tool/src/client/tool/components/ProgramCallRow.module.css';
  let {t, toolName, block, expanded, onToggle, children} = $props();
  const model = $derived(toolRowModel(toolName, block));
  const state = $derived(model.state);
  const denial = $derived(model.autoReviewDenial === null ? null : localizeAutoReviewDenial(model.autoReviewDenial, t));
  // A denied call shows no argument, which includes the description.
  const title = $derived(denial !== null || model.summary === '' ? t('tool.title.generic') : model.summary);
  const subCallCount = $derived(block.subCalls.length);
  const detail = $derived.by(() => {
    if (state === 'error') return denial?.summary ?? t('row.failed');
    if (state === 'stopped') return t('row.stopped');
    if (subCallCount > 0) return subCallCount === 1 ? t('row.subCall') : t('row.subCalls', {count:subCallCount});
    return null;
  });
  // The settled states are visible text; the others are animation only.
  const status = $derived(state === 'error' || state === 'stopped' ? null : stateStatus(state, t));
  const expandable = $derived(state !== 'preparing');
</script>
{#snippet icon()}<IconHubOutlineRegular size={14} />{/snippet}
{#snippet collapsedContent()}<span class={rowCss.sep} data-shimmer-decoration="true" aria-hidden="true"></span><TextShimmer
  className={clsx(css.detail, state === 'error' && rowCss.errorSummary, state === 'stopped' && rowCss.stoppedSummary)} children={detail} />{/snippet}
<div class={css.root} data-program-call={toolName} data-state={state}>{#if status !== null}<span class={rowCss.visuallyHidden}>{status}</span>{/if}<DisclosureRow
  titleClassName={css.description} {icon} {title} running={state === 'running' || state === 'preparing'} open={expanded && expandable} {expandable}
  expandOnRowClick keepContentWhenOpen {onToggle} collapsedContent={detail !== null ? collapsedContent : false} {children} /></div>
