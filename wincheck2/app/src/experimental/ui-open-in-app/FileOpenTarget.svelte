<!-- Port of FileOpenTarget (OpenPathAction.tsx): file associations resolved for the verified path, operations adapted
     without embedding platform behavior in the control; nothing without a desktop. -->
<script>
  import { fileApplications } from './file-applications.svelte.js';
  import OpenTargetButton from './OpenTargetButton.svelte';

  let props = $props();
  const desktop = $derived(props.useOpenInAppDesktop(value => value));
  const absolutePath = $derived(props.absolutePath);
  const reader = $derived(props.applications);
  const loadDesktop = $derived(props.loadDesktop);
  const association = fileApplications(() => absolutePath, () => reader, () => desktop === true);
  $effect(() => {
    if (desktop === null) void loadDesktop();
  });
  const execute = operation => props.openPath(absolutePath, operation.kind === 'reveal' ? 'reveal' : 'open',
    operation.kind === 'application' ? operation.id : undefined);
</script>

{#if desktop === true}{#key absolutePath}<OpenTargetButton kind="file" applications={association.apps} defaultId={association.apps.find(app => app.default)?.id} loading={association.loading} failed={association.failed} prominent={props.empty === true} t={props.t} refresh={association.refresh} report={props.report} {execute} />{/key}{/if}
