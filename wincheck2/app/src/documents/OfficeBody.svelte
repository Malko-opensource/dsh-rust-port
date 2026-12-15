<script>
import ForwardSlot from "../ForwardSlot.svelte";
import OfficeFallbackBody from "./OfficeFallbackBody.svelte";
import {hostFileOf} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/rpc.js";
import {untrack} from "svelte";
let props = $props();
let { tab } = $derived(props.useTabInfo());
let { actions, retainTab } = $derived(props);
let revision = $derived(props.content.kind === 'renderer' ? props.content.revision : undefined);
let unavailable = $derived(props.useStore(state => state.nativeUnavailable[tab.id]));
let effectInput4_0 = $derived(retainTab);
let effectInput5_1 = $derived(tab.id);
let effectInput6_2 = $derived(tab.signal);
$effect(() => { void effectInput4_0; void effectInput5_1; void effectInput6_2; return untrack(() => (((retainTab, tab) => () => { retainTab(tab.id, tab.signal); })(retainTab, tab))()); });
let onNativeUnavailable = $derived.by(() => { void (actions); void (revision); void (tab.id); void (tab.signal); return untrack(() => ((revision, tab, actions) => () => {
        if (revision !== undefined && !tab.signal.aborted)
            actions.nativeUnavailable(tab.id, revision);
    })(revision, tab, actions)); });

</script>

{#snippet fallback()}<OfficeFallbackBody {...props}></OfficeFallbackBody>{/snippet}
{#if (!/\.(?:docx|xlsx|pptx)$/i.test(hostFileOf(props.resourceAddress).path)) || (revision !== undefined && unavailable === revision)}{@render fallback()}{:else}<ForwardSlot request={props.renderSlot('sidebar.right.tab.document.office.native', {
        resourceAddress: props.resourceAddress, content: props.content, onNativeUnavailable,
    }, {hookContext: props.useTabInfo})} {fallback}/>{/if}
