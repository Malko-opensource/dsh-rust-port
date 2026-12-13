<!-- forge-swap.js: the ForwardSlot of a spec run. A React element a spec's handler returned renders in its own React root,
     updated with each new element; any other request goes to the real ForwardSlot. -->
<script>
  let { request, Real, React, createRoot, ...rest } = $props();
  const element = $derived(request !== null && typeof request === 'object' && '$$typeof' in request);
  function host(node) {
    const root = createRoot(node);
    $effect(() => { root.render(request); });
    // Unmounted after the current commit, as unmounting a root while another renders is refused.
    return () => { queueMicrotask(() => { root.unmount(); }); };
  }
</script>
{#if element}<div {@attach host} style:display="contents"></div>{:else}<Real {request} {...rest} />{/if}
