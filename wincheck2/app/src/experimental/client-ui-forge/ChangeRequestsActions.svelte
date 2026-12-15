<!-- Port of ChangeRequestsActions in client-ui-forge/src/client/ChangeRequestsSection.tsx: the count beside the section title. -->
<script>
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { usePanel } = $props();
  const count = $derived(usePanel(snapshot => snapshot.state?.changeRequests.length ?? 0));
</script>
{#if count !== 0}<span class={css.count}>{count}</span>{/if}
