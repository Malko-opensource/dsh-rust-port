<script>
  import BrowseDirectory from './BrowseDirectory.svelte';
  import NativeDirectoryFlow from './NativeDirectoryFlow.svelte';

  let { open, pick, onPicked, onCancel, onError } = $props();
  let browsing = $state(false);

  $effect(() => {
    if (!open) browsing = false;
  });

  function resolvePick(result) {
    if (result?.browse === null) browsing = true;
    else if (typeof result === 'string') onPicked(result);
    else onError('Unexpected folder picker response');
  }
</script>

{#if open}
  {#if browsing}
    <BrowseDirectory {onPicked} {onCancel} />
  {:else}
    <NativeDirectoryFlow {open} {pick} onPicked={resolvePick} {onCancel} {onError} />
  {/if}
{/if}
