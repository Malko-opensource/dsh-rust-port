<!-- Port of packages/client/ui-sidebar-terminal/src/client/AgentTerminalOpener.tsx @ 841f76d: watch Agent terminals while
     the Session header is displayed, so its sidebar store accepts new tabs. Renders nothing; the effect is the whole
     component. -->
<script>
  import { untrack } from 'svelte';
  let { watchAgentTerminals } = $props();
  const watcher = $derived(watchAgentTerminals);
  // [watchAgentTerminals]
  $effect(() => {
    const watch = watcher;
    return untrack(() => watch());
  });
</script>
