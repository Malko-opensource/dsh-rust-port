<script module>
let loaded, pending;
function loadBody() {
  return pending ??= import('./ExcelBody.svelte').then(module => loaded = module.default);
}
</script>
<script>
import {excelFormat} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/excel/format.ts";
import {hostFileOf} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/rpc.js";
import LoadingIndicator from "./LoadingIndicator.svelte";
let props = $props();
let format = $derived(excelFormat(hostFileOf(props.resourceAddress).path));
const cached = loaded;
const request = cached ? undefined : loadBody();
</script>

{#snippet loading()}<LoadingIndicator label={props.t('loading')}></LoadingIndicator>{/snippet}
{#if cached}
  {@const LoadedExcelBody = cached}
  <LoadedExcelBody {...props} format={format} loading={loading}></LoadedExcelBody>
{:else}
  {#await request}
    {@render loading()}
  {:then LoadedExcelBody}
    <LoadedExcelBody {...props} format={format} loading={loading}></LoadedExcelBody>
  {/await}
{/if}
