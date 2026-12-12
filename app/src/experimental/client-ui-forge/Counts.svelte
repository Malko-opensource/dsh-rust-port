<!-- Port of Counts in client-ui-forge/src/client/DiffFile.tsx: a changed file's added and deleted line counts, or its binary label. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  let { file, t } = $props();
</script>
{#if file.binary}<span>{t('diff.binaryLabel')}</span>{:else}<span class={css.counts}><span class={css.added}>{`+${file.additions.toLocaleString('en-US')}`}</span><span class={css.deleted}>{`−${file.deletions.toLocaleString('en-US')}`}</span></span>{/if}
