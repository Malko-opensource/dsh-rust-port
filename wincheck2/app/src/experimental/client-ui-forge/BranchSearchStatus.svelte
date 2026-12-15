<!-- Port of branchSearchStatus in client-ui-forge/src/client/branch-search.tsx: reading, a failed read with a retry, or no match. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  let { status } = $props();
  const t = $derived(status.t);
</script>
{#if status.kind === 'loading'}<div class={status.className} role="status"><StateDot state="ongoing" />{t('diff.base.loading')}</div>{:else if status.kind === 'failed'}<div class={status.className} role="status"><span>{t('toast.branchesFailed')}</span><Button size="sm" variant="outline" onClick={status.retry}>{t('retry')}</Button></div>{:else}<div class={status.className}>{t('diff.base.empty')}</div>{/if}
