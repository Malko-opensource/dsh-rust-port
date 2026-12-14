<!-- Port of packages/client/ui-sidebar-terminal/src/client/LazyTerminalBody.tsx @ 841f76d: load xterm only after a
     terminal body is mounted. Renders nothing (React's Suspense fallback is null) until the chunk arrives; the module
     promise is shared by every body, as React.lazy caches it. -->
<script module>
  let loading;
  const loadBody = () => (loading ??= import('./TerminalBody.svelte'));
</script>
<script>
  let props = $props();
</script>

{#await loadBody() then loaded}<loaded.default {...props} />{/await}
