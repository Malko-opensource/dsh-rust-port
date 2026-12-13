<script>
import Preview from "./Preview.svelte";
let { src, alt, loadingLabel, failedLabel } = $props();
</script>

{#key src}<Preview src={src} alt={alt} loadingLabel={loadingLabel} failedLabel={failedLabel}></Preview>{/key}
