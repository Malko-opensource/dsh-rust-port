<!-- action-cards-swap.js: a Svelte snippet a port hands a spec's React component (the card frame's summary and
     fallback), rendered where React places this host (office-bridge.svelte.js svelteInReact). -->
<script>
  let { snippet } = $props();
</script>
{@render snippet()}
