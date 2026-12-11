<script>
  let {value} = $props();
  function invalid(child) {
    throw new TypeError('Unsupported slot child: '+Object.prototype.toString.call(child));
  }
</script>

{#snippet renderValue(child)}
  {#if child != null && typeof child !== 'boolean'}
    {#if typeof child === 'function'}
      {@render child()}
    {:else if typeof child === 'string' || typeof child === 'number' || typeof child === 'bigint'}
      {String(child)}
    {:else if typeof child[Symbol.iterator] === 'function'}
      {#each Array.from(child) as item}{@render renderValue(item)}{/each}
    {:else if typeof child.then === 'function'}
      {#await child then resolved}{@render renderValue(resolved)}{/await}
    {:else}
      {invalid(child)}
    {/if}
  {/if}
{/snippet}

{@render renderValue(value)}
