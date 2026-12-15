<!-- A React component rendered from Svelte in its own root (office-bridge.svelte.js reactInSvelte), for a spec's own
     React stand-in of a module a port renders. -->
<script>
  let { component, React, createRoot, ...rest } = $props();
  // Created by the host's attachment, once the host is set.
  function effects(host) {
    const root = createRoot(host);
    $effect(() => {
      const props = { ...rest };
      root.render(React.createElement(component, props));
    });
    // Unmounted after the current commit, as unmounting a root while another renders is refused.
    return () => { queueMicrotask(() => { root.unmount(); }); };
  }
</script>
<div {@attach effects} style:display="contents"></div>
