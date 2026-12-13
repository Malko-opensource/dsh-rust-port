<!-- Port of ConnectionRow in client-ui-forge/src/client/EnvironmentRows.tsx: the Session's panel stream ended; Retry. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import { IconWarningTriangleOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { usePanel, reconnect, t } = $props();
  const disconnected = $derived(usePanel(snapshot => snapshot.disconnected));
</script>
{#if disconnected}<div class={css.envRow} role="status" data-session-panel-row="" data-forge-connection=""><span data-row-part="body"><span data-row-part="icon" aria-hidden="true"><IconWarningTriangleOutlineRegular size={16} /></span><span data-row-part="lines"><span data-row-part="content"><span class={css.statusTitle}>{t('connection.title')}</span></span><span data-row-part="detail">{t('connection.detail')}</span></span></span><span data-row-part="trailing"><Button size="sm" variant="outline" onClick={reconnect}>{t('retry')}</Button></span></div>{/if}
