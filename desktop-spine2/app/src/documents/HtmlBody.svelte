<script>
import HtmlFrame from "./HtmlFrame.svelte";
import BasicHtmlFrame from "./BasicHtmlFrame.svelte";
import {untrack} from "svelte";
let { content, resourceAddress, readRelated, useTabInfo, useInteractivePreview, addResource, setResources, t, } = $props();
let interactivePreview = $derived(useInteractivePreview(value => value));
let { tab } = $derived(useTabInfo());
let effectInput2_0 = $derived(interactivePreview);
let effectInput3_1 = $derived(setResources);
$effect(() => { void effectInput2_0; void effectInput3_1; return untrack(() => (((interactivePreview, setResources) => () => {
        if (!interactivePreview)
            setResources([]);
    })(interactivePreview, setResources))()); });
let frameName = $derived(`dsh-sidebar-html-${tab.id}`);

</script>

{#if content.kind !== 'bytes'}{:else}{#if !interactivePreview}<BasicHtmlFrame data={content.data} frameName={frameName} t={t}></BasicHtmlFrame>{:else}{#key resourceAddress}<HtmlFrame data={content.data} resourceAddress={resourceAddress} readRelated={readRelated} signal={tab.signal} frameName={frameName} addResource={addResource} setResources={setResources} t={t}></HtmlFrame>{/key}{/if}{/if}
