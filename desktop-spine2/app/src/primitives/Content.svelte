<!-- Renders a React-node-shaped value: snippet, text, number, or an array of them. null, undefined and booleans render nothing. -->
<script>
let { node } = $props();
</script>
{#snippet part(value)}{#if typeof value === "function"}{@render value()}{:else if Array.isArray(value)}{#each value as item}{@render part(item)}{/each}{:else if typeof value === "string" || typeof value === "number" || typeof value === "bigint"}{value}{/if}{/snippet}
{@render part(node)}
