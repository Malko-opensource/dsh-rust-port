<!-- forge-swap.js: a spec's React SessionProvider as a Svelte port renders it. The spec's provider records the session it
     is given and renders its children; here it renders in a detached React root with the session on every change, and
     the port's children render in place. -->
<script>
  let { Provider, React, createRoot, session, children } = $props();
  const root = createRoot(document.createElement('div'));
  $effect(() => { root.render(React.createElement(Provider, { session, children: null })); });
  $effect(() => () => { queueMicrotask(() => { root.unmount(); }); });
</script>
{@render children?.()}
