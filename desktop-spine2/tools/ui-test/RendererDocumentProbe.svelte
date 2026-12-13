<script>
  import {onDestroy} from 'svelte';
  let {useDocumentPortal,useDocumentViewport,capture,cleanup} = $props();
  const Portal = $derived(useDocumentPortal());
  const viewport = $derived(useDocumentViewport());
  onDestroy(() => cleanup?.());
</script>
<section data-plugin="probe">
  <Portal onKeyDownCapture={capture}><output>{viewport.width}×{viewport.height}</output></Portal>
</section>
