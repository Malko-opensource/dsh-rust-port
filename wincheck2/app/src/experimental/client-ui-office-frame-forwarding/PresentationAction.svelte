<!-- Port of client-ui-office-frame-forwarding/src/client/PresentationAction.tsx: playback in the document toolbar. -->
<script>
  import { IconPlayOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import FileToolbarButton from './FileToolbarButton.svelte';
  let { useTabInfo, useStore, t } = $props();
  const tab = $derived(useTabInfo().tab);
  const action = $derived(useStore(state => state.byTab[tab.id]));
</script>
{#snippet play()}<IconPlayOutlineRegular />{/snippet}
{#if action !== undefined}<FileToolbarButton icon={play} label={t('play')} disabled={action.disabled} onClick={action.play} />{/if}
