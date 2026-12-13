<script module>
let pendingPdf, loadedPdf;
function loadPdf(){return pendingPdf ??= import('./PdfBody.svelte').then(module => loadedPdf=module.default);}
</script>
<script>
import LoadingIndicator from "./LoadingIndicator.svelte";
let props = $props();

const cached=loadedPdf;
const pending=cached ? undefined : loadPdf();
</script>

{#snippet loading()}<LoadingIndicator label={props.t('loading')}></LoadingIndicator>{/snippet}
{#if cached}{@const Body=cached}<Body {...props} {loading}/>{:else}{#await pending}{@render loading()}{:then Body}<Body {...props} {loading}/>{/await}{/if}
