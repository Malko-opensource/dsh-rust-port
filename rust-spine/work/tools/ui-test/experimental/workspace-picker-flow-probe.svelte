<!-- Probe occupant of a `*.directoryFlow` hole (original specs' ProbeFlow / flowProbe): one button that reports a fixed
     picked path while the flow is open, disabled while the owner adopts. `record`, when injected, receives the live
     owner props so a test can drive onPicked / onCancel / onError like a composed flow package. -->
<script>
  let props = $props();
  // svelte-ignore state_referenced_locally
  props.record?.(props);
</script>
{#if props.open}<button type="button" data-testid="directory-flow" data-busy={String(props.busy)} disabled={props.busy}
  onclick={() => { props.onPicked('/tmp/project'); }}>probe pick</button>{/if}
