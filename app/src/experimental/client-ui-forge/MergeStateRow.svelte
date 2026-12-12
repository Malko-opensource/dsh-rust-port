<!-- Port of MergeStateRow in client-ui-forge/src/client/ChangeRequestCard.tsx: conflicts with the base, and the branch update. -->
<script>
  import ChangeRequestGlyph from './ChangeRequestGlyph.svelte';
  import MergeRow from './MergeRow.svelte';
  let { entry, snapshot, updateBranch, t } = $props();
  const merge = $derived(snapshot.mergeability === 'mergeable'
    ? t('change.merge.mergeable')
    : snapshot.mergeability === 'conflicting' ? t('change.merge.conflicting', { base: snapshot.baseBranch }) : t('change.merge.unknown'));
</script>
{#snippet glyph()}<ChangeRequestGlyph tone="merged" tinted={false} size={16} />{/snippet}
<MergeRow {entry} {snapshot} value={merge} {updateBranch} icon={glyph} tone={snapshot.mergeability === 'conflicting' ? 'error' : undefined} {t} />
