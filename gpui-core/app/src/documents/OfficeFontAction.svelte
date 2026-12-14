<script>
import ForwardSlot from "../ForwardSlot.svelte";
import FontNotice from "./FontNotice.svelte";
let { content, useTabInfo, useStore, useDocumentPortal, t, renderSlot } = $props();
let { tab } = $derived(useTabInfo());
let held = $derived(useStore(state => state.byTab[tab.id]));
let Portal = $derived(useDocumentPortal());

</script>

<ForwardSlot request={renderSlot('sidebar.right.tab.document.office.native.action', { content }, {
            hookContext: useTabInfo,
        })}/>{#if content.kind === 'renderer' && held?.revision === content.revision && held.file !== undefined && 'missingFonts' in held.file}{#key content.revision}<FontNotice fonts={held.file.missingFonts} t={t} Portal={Portal}></FontNotice>{/key}{/if}
