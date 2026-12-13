<!-- Stands in for FrameForwardingAttempt.svelte in the RetainedViews parity test: logs its mount, prop updates and unmount. -->
<script>
  import { untrack } from 'svelte';
  let props = $props();
  // Keyed on the value, as the React probe's effect dependency is.
  const visible = $derived(props.useTabInfo().tab.visible);
  $effect(() => untrack(() => { props.log(['mount', props.resourceAddress]); return () => { props.log(['unmount', props.resourceAddress]); }; }));
  $effect(() => { const shown = visible; untrack(() => { props.log(['visible', props.resourceAddress, shown]); }); });
</script>
<span data-held={props.resourceAddress}></span>
