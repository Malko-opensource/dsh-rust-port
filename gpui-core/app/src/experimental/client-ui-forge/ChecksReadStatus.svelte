<!-- Port of ChecksReadStatus in client-ui-forge/src/client/ChangeRequestOverview.tsx: a complete-checks read in progress or failed. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import overview from '../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  let { read, retry, t } = $props();
</script>
{#if read.kind === 'loading'}<div class={overview.menuStatus} role="status"><StateDot state="ongoing" size={12} />{t('change.checks.loading')}</div>{:else if read.kind === 'failed'}<div class={overview.menuStatus} role="status"><span>{t('change.checks.loadFailed', { message: read.message })}</span><Button size="sm" variant="outline" onClick={retry}>{t('change.checks.retry')}</Button></div>{/if}
