<script>
  import ForwardSlot from '../../app/src/ForwardSlot.svelte';
  let { renderSlot } = $props();
</script>

<ForwardSlot request={renderSlot('shell.overlay', {})} />
