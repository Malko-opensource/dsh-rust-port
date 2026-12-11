<script module>
export {imageMediaType} from "./image-media.js";
</script>
<script>
import LoadedImage from "./LoadedImage.svelte";
import LoadingIndicator from "./LoadingIndicator.svelte";
import {DEFAULT_ZOOM} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/zoom/store.js";
import {imageMediaType} from "./image-media.js";
import {pathPartsOf} from "../ported/packages/util/workspace-path/src/index.ts";
import {hostFileOf} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/rpc.js";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/image/ImageBody.module.css";
import {untrack} from "svelte";
let props = $props();
let { getTriggerProps } = $derived(props.useContextMenu());
let { content, resourceAddress, t } = $derived(props);
let { tab } = $derived(props.useTabInfo());
let preference = $derived(props.useStore(state => state.byTab[tab.id] ?? DEFAULT_ZOOM));
let path = $derived.by(() => { void (resourceAddress); return untrack(() => (((resourceAddress) => () => hostFileOf(resourceAddress).path)(resourceAddress))()); });
let mediaType = $derived(imageMediaType(path));
let data = $derived(content.kind === 'bytes' ? content.data : undefined);
let source = $state.raw(undefined);
function setSource(next){source=typeof next==="function"?next(source):next;}
let setPreference = $derived.by(() => { void (props.actions); void (tab.id); return untrack(() => ((tab, props) => (value) => {
        props.actions.zoom(tab.id, value);
    })(tab, {actions:props.actions})); });
let effectInput10_0 = $derived(props.retainTab);
let effectInput11_1 = $derived(tab.id);
let effectInput12_2 = $derived(tab.signal);
$effect(() => { void effectInput10_0; void effectInput11_1; void effectInput12_2; return untrack(() => (((tab, props) => () => { props.retainTab(tab.id, tab.signal); })(tab, {retainTab:props.retainTab}))()); });
let effectInput14_0 = $derived(data);
let effectInput15_1 = $derived(mediaType);
let effectInput16_2 = $derived(path);
$effect(() => { void effectInput14_0; void effectInput15_1; void effectInput16_2; return untrack(() => (((data, mediaType, path, setSource) => () => {
        if (data === undefined || mediaType === undefined)
            return;
        let url;
        try {
            const file = new File([data], pathPartsOf(path).name, { type: mediaType });
            url = URL.createObjectURL(file);
            setSource({ kind: 'ready', data, mediaType, url, file });
        }
        catch {
            setSource({ kind: 'failed', data, mediaType });
        }
        return () => {
            if (url !== undefined)
                URL.revokeObjectURL(url);
        };
    })(data, mediaType, path, setSource))()); });
let { name } = $derived(pathPartsOf(path));
let labels = $derived({
        controls: t('zoomControls'), menu: t('zoomMenu'), out: t('zoomOut'), into: t('zoomIn'),
        fitWidth: t('zoomFitWidth'), value: percent => t('zoomValue', { percent }),
    });

</script>

{#if data === undefined || mediaType === undefined}<p class={css.status} role={"alert"}>{t('unsupported')}</p>{:else}{#if source?.data !== data || source.mediaType !== mediaType}<LoadingIndicator label={t('loading')}></LoadingIndicator>{:else}{#if source.kind === 'failed'}<p class={css.status} role={"alert"}>{t('failed')}</p>{:else}{#key source.url}<LoadedImage fileDrag={props.fileDrag} contextMenuProps={getTriggerProps({ kind: 'image', value: { sessionId: props.sessionId, path, url: source.url, mediaType } })} resourceAddress={resourceAddress} url={source.url} name={name} file={source.file} preference={preference} onPreference={setPreference} labels={labels} signal={tab.signal} scrollportRef={props.scrollportRef} t={t}></LoadedImage>{/key}{/if}{/if}{/if}
