<!-- session-panel-swap.js: the ForwardSlot or FactoryOutlet of a spec run. Whatever a spec's renderSlot returned that is
     not a product slot request (a React element, null, text) is a React node, rendered in its own React root and
     updated with each new node; a product request goes to the real outlet. -->
<script>
  let { request, Real, React, createRoot, ...rest } = $props();
  const product = $derived(request !== null && typeof request === 'object' && !('$$typeof' in request) && !Array.isArray(request));
  function host(node) {
    const root = createRoot(node);
    $effect(() => { root.render(request ?? null); });
    // Unmounted after the current commit, as unmounting a root while another renders is refused.
    return () => { queueMicrotask(() => { root.unmount(); }); };
  }
</script>
{#if product}<Real {request} {...rest} />{:else}<div {@attach host} style:display="contents"></div>{/if}
