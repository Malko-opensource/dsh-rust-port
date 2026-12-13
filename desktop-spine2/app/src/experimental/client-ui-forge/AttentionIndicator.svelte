<!-- Port of client-ui-forge/src/client/AttentionIndicator.tsx: mark while a bound change request needs attention. -->
<script>
  import { needsAttention } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { usePanel, t } = $props();
  const attention = $derived(usePanel(snapshot => snapshot.state?.changeRequests.some(needsAttention) === true));
</script>
{#if attention}<span class={css.attention} data-forge-attention=""><span class={css.visuallyHidden}>{t('header.attention')}</span></span>{/if}
