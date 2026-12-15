<!-- The `widthControls` local slot probe of the ui2-core ConversationContent parity: the phase and container it got. -->
<script>
  let {container, phase} = $props();
</script>
<s data-width-controls="" data-phase={phase} data-container={container?.tagName ?? ''}></s>
