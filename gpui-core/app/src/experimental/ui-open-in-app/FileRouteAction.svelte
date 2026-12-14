<!-- Port of FileRouteAction.tsx: file actions for delivery and changed-file routes, without bypassing the owning
     Session's authorization route; nothing without a desktop. -->
<script>
  import { fileApplications } from './file-applications.svelte.js';
  import { queryRoute } from './file-route.js';
  import OpenTargetButton from './OpenTargetButton.svelte';

  let props = $props();
  const actionUrl = $derived(props.actionUrl);
  const available = $derived(props.available);
  const association = fileApplications(() => actionUrl, () => queryRoute, () => available);
  const execute = operation => props.onAction(operation.kind === 'reveal' ? 'reveal' : 'open', operation.kind === 'application' ? operation.id : undefined);
</script>

{#if available}{#key actionUrl}<OpenTargetButton kind="file" applications={association.apps} defaultId={association.apps.find(app => app.default)?.id} failed={association.failed} loading={association.loading} busy={props.pending} refresh={association.refresh} t={props.t} report={props.report} {execute} />{/key}{/if}
