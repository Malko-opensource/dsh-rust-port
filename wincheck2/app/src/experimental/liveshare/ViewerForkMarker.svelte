<script>
// Port of ViewerForkMarker (viewer-session-row.tsx): the branch lineage marker of a read-only fork row.
import Tooltip from '../../primitives/Tooltip.svelte';
import { IconBranchOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
let { sessionId, useSessions, t } = $props();
// Liveshare interprets its own lineage projection without retaining every listed Session.
const lineage = $derived(useSessions((list) => {
  const values = list.byId[sessionId]?.projectionValues;
  const value = values?.['forkLineage'];
  if (typeof value !== 'object' || value === null || Array.isArray(value)
    || value.origin !== 'fork' || value.workspaceReadOnly !== true) return undefined;
  return typeof value.sourceSessionId === 'string' ? value.sourceSessionId : '';
}));
const sourceTitle = $derived(useSessions(list => lineage ? list.byId[lineage]?.title : undefined));
const label = $derived(sourceTitle ? t('viewer.row.forkSource', { title: sourceTitle }) : t('viewer.row.fork'));
</script>
{#if lineage !== undefined}<Tooltip {label}>{#snippet children(attach, events)}<span data-liveshare-fork-marker="" use:attach {...events({})}><IconBranchOutlineRegular size={14} /></span>{/snippet}</Tooltip>{/if}
