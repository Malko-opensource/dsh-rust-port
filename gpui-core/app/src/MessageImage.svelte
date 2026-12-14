<script>
import {singleFit,dimensionsOf} from "./ported/packages/client/ui-attachment/src/image-dimensions.js";
import {untrack} from "svelte";
import {IconLoadingOutlineRegular} from "./ported/packages/client/ui-primitives/src/client/icons/index.ts";
import DraggableImage from "./attachments/DraggableImage.svelte";
import ImageLightbox from "./primitives/ImageLightbox.svelte";
import {IconRefreshOutlineRegular} from "./ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {nativeControlProps} from "./primitives/control-dom.js";
import {primaryClick} from "./primitives/control-dom.js";
import css from "./ported/packages/client/ui-attachment/src/MessageImage.module.css";
let { image, load, variant, labels, fileDrag, getTriggerProps }=$props();

let preview = $derived('preview' in image ? image.preview : undefined);
let attachment = $derived('attachment' in image ? image.attachment : undefined);
let loaded=$state.raw(untrack(() => attachment === undefined ? null : (load.peek?.(attachment) ?? null))); function setLoaded(next){loaded=next;}
let error = $state.raw(false);
function setError(next) { error = typeof next==="function" ? next(error) : next; }
let open = $state.raw(false);
function setOpen(next) { open = typeof next==="function" ? next(open) : next; }
let attempt = $state.raw(0);
function setAttempt(next) { attempt = typeof next==="function" ? next(attempt) : next; }
const request = () => { setAttempt(a => a + 1); };
const close = () => { setOpen(false); };
let dimensions = $derived.by(() => dimensionsOf(image));
let fit = $derived.by(() => {
        if (variant !== 'single')
            return undefined;
        return dimensions === undefined
            ? { width: 240, height: 240, objectPosition: 'center' }
            : singleFit(dimensions);
    });
let hookInput0 = $derived(attachment);
let hookInput1 = $derived(load);
let hookInput2 = $derived(attempt);
$effect(() => { void hookInput0; void hookInput1; void hookInput2; return untrack(() => {
        if (attachment === undefined)
            return;
        let live = true;
        setError(false);
        setLoaded(load.peek?.(attachment) ?? null);
        void load(attachment).then((url) => { if (live)
            setLoaded(url); }).catch(() => { if (live)
            setError(true); });
        return () => { live = false; };
    }); });
let src = $derived(preview?.url ?? loaded);
let label = $derived(('attachment' in image ? image.label : undefined)
        ?? preview?.name ?? attachment?.name ?? labels.image);
let contextMenuProps = $derived(getTriggerProps(src === null ? undefined : { kind: 'image', value: {
            url: src, name: label, ...(attachment === undefined ? {} : { mediaType: attachment.mediaType }),
        } }));
let loadingThumbnail = $derived(variant === 'thumbnail' && src === null);
</script>
{#if error}<button type={"button"} class={css.error} data-variant={variant} title={variant === 'thumbnail' ? labels.loadFailed : undefined} aria-label={variant === 'thumbnail' ? labels.loadFailed : undefined} onclick={primaryClick(request)}>{#if variant === 'thumbnail'}<span aria-hidden={"true"}><IconRefreshOutlineRegular></IconRefreshOutlineRegular></span>{:else}{labels.loadFailed}{/if}</button>{:else}<button type={"button"} class={css.frame} data-variant={variant} style={nativeControlProps({style:fit === undefined ? undefined : { width: fit.width, height: fit.height }}).style} title={loadingThumbnail ? labels.loading : labels.open} aria-label={loadingThumbnail ? labels.loading : labels.openNamed(label)} aria-busy={loadingThumbnail || undefined} {...nativeControlProps(contextMenuProps ?? {})} onclick={primaryClick(() => { if (src !== null)
        setOpen(true); })}>{#if src === null}<span class={css.loading} aria-hidden={loadingThumbnail || undefined}>{#if loadingThumbnail}<IconLoadingOutlineRegular className={css.spinner}></IconLoadingOutlineRegular>{:else}{labels.loading}{/if}</span>{:else}<DraggableImage fileDrag={fileDrag} src={src} alt={label} name={preview?.name ?? attachment?.name ?? 'image'} style={fit === undefined ? undefined : { objectPosition: fit.objectPosition }}></DraggableImage>{/if}</button>{#if open && src !== null}<ImageLightbox src={src} alt={label} labels={labels.lightbox} onClose={close} contextMenuProps={contextMenuProps}></ImageLightbox>{/if}{/if}
