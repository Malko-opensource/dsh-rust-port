<script>
  let { tree, onUncaughtError } = $props();
  let live = $state(true);
  export function release() { live = false; }
</script>
<svelte:boundary onerror={onUncaughtError}>
  {#if live}<tree.component {...tree.props} />{/if}
</svelte:boundary>
