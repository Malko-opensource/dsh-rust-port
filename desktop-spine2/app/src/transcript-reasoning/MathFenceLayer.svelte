<!-- Port of MathFenceLayer (ui-chat fence/FenceLayers.tsx @841f76d): a `math` fence shows display TeX once its document
     settles; while it streams, the inner code block shows the source so a partial formula never renders as an error. -->
<script>
  import FenceMathBlock from '../primitives/FenceMathBlock.svelte';
  let {code, streaming, children} = $props();
</script>

{#if streaming}{@render children?.()}{:else}<FenceMathBlock {code} />{/if}
