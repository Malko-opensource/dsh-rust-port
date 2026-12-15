<!-- Port of packages/client/ui-schedule/src/client/ScheduleCatalogAction.tsx: the current-Session reminder catalog,
     rendered only while the current Peer may list this Session's reminders. -->
<script>
  import SessionScheduleCatalog from './SessionScheduleCatalog.svelte';
  let props = $props();
  const allowed = $derived(props.useAccess('schedule/list'));
</script>
{#if allowed}<SessionScheduleCatalog {...props} />{/if}
