<!-- Port of client-ui-office-frame-forwarding/src/client/RetainedViews.tsx: app-owned portals keep Office state while
     sidebar bodies detach. Each retained occurrence renders into its stable target, including detached hidden bodies;
     an occurrence keeps its instance while its key stays, as the original's keyed portal does. -->
<script>
  import HeldPortal from './HeldPortal.svelte';
  /** useViews: the framework-bound hook of the retained Office bodies. */
  let { useViews } = $props();
  const held = $derived(useViews(views => views));
</script>
{#each held as view (String(view.key))}<HeldPortal {view} />{/each}
