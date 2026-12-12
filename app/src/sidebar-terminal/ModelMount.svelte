<!-- TerminalBody's `useEffect(() => model.mount(), [model])` (terminal.tsx:29). React runs it after the screen's layout
     effects, so a remounted body paints the retained render frame before mount() reconnects and clears it. A parent
     $effect would run before TerminalScreen's effects; rendered as TerminalBody's last node, this component's effect
     runs after them, as React orders it. Renders nothing. -->
<script>
  import { untrack } from 'svelte';
  let { model } = $props();
  const owner = $derived(model);
  // [model]
  $effect(() => {
    const view = owner;
    return untrack(() => view.mount());
  });
</script>
