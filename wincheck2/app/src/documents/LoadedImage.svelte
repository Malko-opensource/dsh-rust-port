<script>
import ZoomViewport from "./ZoomViewport.svelte";
import LoadingIndicator from "./LoadingIndicator.svelte";
import DraggableImage from "../attachments/DraggableImage.svelte";
import {bindImagePan} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/image/pan.ts";
import {zoomSurfaceClass} from "./zoom-geometry.js";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/image/ImageBody.module.css";
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import {nativeControlProps} from "../primitives/control-dom.js";
let { url, name, file, resourceAddress, preference, onPreference, labels, signal, scrollportRef, t, fileDrag, contextMenuProps, } = $props();
const releasePan = popupRef(untrack(() => undefined));
let attachImage = $derived.by(() => {  return untrack(() => ((releasePan) => (image) => {
        releasePan.current?.();
        releasePan.current = image === null ? undefined : bindImagePan(image);
    })(releasePan)); });
let state = $state.raw(untrack(() => 'loading'));
function setState(next){state=typeof next==="function"?next(state):next;}
let width = $state.raw(undefined);
function setWidth(next){width=typeof next==="function"?next(width):next;}

</script>

<ZoomViewport preference={preference} intrinsicWidth={width} horizontalInset={24} labels={labels} signal={signal} scrollportRef={scrollportRef} onPreference={onPreference}><div class={css.frame} data-image-preview={true}>{#if state === 'loading'}<LoadingIndicator label={t('loading')}></LoadingIndicator>{/if}{#if state === 'failed'}<p class={css.status} role={"alert"}>{t('failed')}</p>{/if}<div class={`${css.surface} ${zoomSurfaceClass}`} data-document-zoom-surface={true} style={nativeControlProps({style:{ '--document-zoom-width': `${width ?? 0}px` }}).style} hidden={state !== 'ready'}><DraggableImage fileDrag={fileDrag} {...contextMenuProps} resourceAddress={resourceAddress} ref={attachImage} className={css.image} src={url} alt={t('preview', { name })} decoding={"async"} name={name} original={file} referrerPolicy={"no-referrer"} onLoad={(event) => { setWidth(event.currentTarget.naturalWidth); setState('ready'); }} onError={() => { setState('failed'); }}></DraggableImage></div></div></ZoomViewport>
