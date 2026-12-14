<!-- Port of Preview in client-ui-office-frame-forwarding/src/client/Preview.tsx: the tab's retained native body; the
     document preview renders this slot only for DOCX, XLSX, and PPTX sources. It hands the retained views its props on
     each change, as the original does on each render. -->
<script>
  import { untrack } from 'svelte';
  const props = $props();
  const signal = $derived(props.useTabInfo().tab.signal);
  const views = $derived(props.office.views);
  // Created by the mount element's attachment, once the element is set.
  function effects(mount) {
    $effect(() => {
      const retained = views, owner = signal;
      return untrack(() => retained.attach(owner, mount, { ...props }));
    });
    $effect(() => {
      const shown = { ...props };
      untrack(() => { props.office.views.update(signal, shown); });
    });
  }
</script>
<div {@attach effects} style:height="100%" style:min-height="0"></div>
