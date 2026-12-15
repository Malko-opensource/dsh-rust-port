<!-- Port of Annotation in client-ui-forge/src/client/DiffFile.tsx: one annotation's frame, which holds the content its
     source's `forge.diff.line.annotation` entry draws (the slot request `handlers.annotation` returns, or null). -->
<script>
  import { getAllContexts, mount, unmount } from 'svelte';
  import ForwardSlot from '../../ForwardSlot.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  let { path, item, handlers } = $props();
  // Known difference: React asks for the content on every render of the lines; the port asks when the path, the
  // annotation or the handlers change, and a request for the same owner renders the same entry.
  const shownPath = $derived(path);
  const shownItem = $derived(item);
  const shownHandlers = $derived(handlers);
  const content = $derived(shownHandlers.annotation(shownPath, shownItem));
  // The content is mounted into the frame while there is one, so a frame without content stays empty, as React draws it
  // (an {#if} block would leave its anchor in the frame).
  const contexts = getAllContexts();
  function slot(node) {
    const slotProps = $state({ request: null });
    let instance = null;
    $effect(() => {
      const request = content;
      if (request == null) {
        if (instance !== null) { void unmount(instance); instance = null; }
        return;
      }
      slotProps.request = request;
      instance ??= mount(ForwardSlot, { target: node, props: slotProps, context: contexts });
    });
    return () => { if (instance !== null) void unmount(instance); };
  }
</script>
<div class={css.annotation} data-forge-annotation={`${shownItem.source}/${shownItem.annotation.key}`} {@attach slot}></div>
