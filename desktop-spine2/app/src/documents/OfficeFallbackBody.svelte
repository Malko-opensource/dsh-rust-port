<script>
import ForwardSlot from "../ForwardSlot.svelte";
import LoadingIndicator from "./LoadingIndicator.svelte";
import FileTypeIcon from "../primitives/FileTypeIcon.svelte";
import Button from "../primitives/Button.svelte";
import {officeFallback} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/office/fallback.ts";
import {classifyFileType} from "../ported/packages/client/ui-primitives/src/client/file-classification.js";
import {pathPartsOf} from "../ported/packages/util/workspace-path/src/index.ts";
import {hostFileOf} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/rpc.js";
import common from "../ported/packages/client/ui-sidebar-documentpreview/src/client/TextPreview.module.css";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/office/OfficeBody.module.css";
import {untrack} from "svelte";
let props = $props();
let { tab } = $derived(props.useTabInfo());
let { load, resourceAddress, t } = $derived(props);
let request = $derived(props.content.kind === 'renderer' ? props.content : undefined);
let revision = $derived(request?.revision);
let held = $derived(props.useStore(state => state.byTab[tab.id]));
let view = $derived(held?.revision === revision ? held : undefined);
let settled = $derived(view?.file !== undefined || view?.failure !== undefined);
let effectInput7_0 = $derived(revision);
let effectInput8_1 = $derived(resourceAddress);
let effectInput9_2 = $derived(tab.id);
let effectInput10_3 = $derived(tab.signal);
let effectInput11_4 = $derived(load);
let effectInput12_5 = $derived(settled);
$effect(() => { void effectInput7_0; void effectInput8_1; void effectInput9_2; void effectInput10_3; void effectInput11_4; void effectInput12_5; return untrack(() => (((request, settled, tab, load, resourceAddress) => () => {
        if (request === undefined || settled || tab.signal.aborted)
            return;
        const controller = new AbortController();
        const signal = AbortSignal.any([controller.signal, tab.signal]);
        load(tab.id, request.revision, hostFileOf(resourceAddress), signal, request.loaded, request.failed);
        return () => { controller.abort(); };
    })(request, settled, tab, load, resourceAddress))()); });
let file = $derived(view?.file);

</script>

{#if request === undefined}{:else}{#if view?.failure !== undefined}{@const { name } = pathPartsOf(resourceAddress)}<div class={common.empty} data-textpreview-failed={view.failure.code}><FileTypeIcon kind={classifyFileType(name)} size={36}></FileTypeIcon><p class={common.emptyLine}>{view.failure.message}</p><Button size={"sm"} onClick={request.reload}>{t('retry')}</Button></div>{:else}{#if file === undefined}<LoadingIndicator label={t('loading')}></LoadingIndicator>{:else}<div class={css.body}><ForwardSlot request={props.renderSlot(officeFallback(hostFileOf(resourceAddress).path) === 'spreadsheet'
            ? 'sidebar.right.tab.document.office.spreadsheet' : 'sidebar.right.tab.document.office.pdf', {
            resourceAddress, content: { kind: 'bytes', data: file.data }, wrap: props.wrap, scrollportRef: props.scrollportRef,
            addResource: props.addResource, setResources: props.setResources,
        }, { entryKey: '@deepseek-ai/dsh-client-ui-sidebar-documentpreview/office', hookContext: props.useTabInfo })}/></div>{/if}{/if}{/if}
