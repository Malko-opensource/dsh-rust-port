<script module>
import {DOCUMENT_ZOOM} from "../ported/packages/client/ui-primitives/src/client/document-zoom.ts";
function steppedZoom(zoom, direction) {
    const step = direction === -1 ? Math.ceil(zoom / DOCUMENT_ZOOM.step) - 1 : Math.floor(zoom / DOCUMENT_ZOOM.step) + 1;
    return Math.min(DOCUMENT_ZOOM.maximum, Math.max(DOCUMENT_ZOOM.minimum, step * DOCUMENT_ZOOM.step));
}
</script>
<script>
import Tooltip from "../primitives/Tooltip.svelte";
import Button from "../primitives/Button.svelte";
import Menu from "../primitives/Menu.svelte";
import {IconChevronDownOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconPlusOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../ported/packages/client/ui-primitives/src/client/ZoomControls.module.css";
import clsx from "clsx";
import {untrack} from "svelte";
let { zoom, fit, className, labels, visible, onZoom, onActiveChange, } = $props();
let open = $state.raw(untrack(() => false));
function setOpen(next){open=typeof next==="function"?next(open):next;}
let hovered = $state.raw(untrack(() => false));
function setHovered(next){hovered=typeof next==="function"?next(hovered):next;}
let focused = $state.raw(untrack(() => false));
function setFocused(next){focused=typeof next==="function"?next(focused):next;}
let displayZoom = $derived(transient ?? zoom);
let effectInput7_0 = $derived(focused);
let effectInput8_1 = $derived(hovered);
let effectInput9_2 = $derived(onActiveChange);
let effectInput10_3 = $derived(open);
$effect(() => { void effectInput7_0; void effectInput8_1; void effectInput9_2; void effectInput10_3; return untrack(() => (((onActiveChange, open, hovered, focused) => () => { onActiveChange(open || hovered || focused); })(onActiveChange, open, hovered, focused))()); });
let items = $derived([
        ...(fit === undefined ? [] : [{ id: 'fit', label: fit.label }, { type: 'separator', id: 'fit-scale' }]),
        ...DOCUMENT_ZOOM.presets.map(value => ({ id: String(value), label: labels.value(value * 100) })),
    ]);
let selectedId = $derived(fit?.selected === true ? 'fit'
        : DOCUMENT_ZOOM.presets.some(value => value === displayZoom) ? String(displayZoom) : undefined);
let transient = $derived.by(() => { void zoom; return undefined; });
export function showZoom(value){transient=value;}
</script>

<div class={clsx(css.panel, visible && css.visible, className)} role={"toolbar"} aria-label={labels.controls} data-document-zoom-controls={true} data-document-zoom-visible={visible || undefined} onpointerenter={(event) => { if (event.pointerType !== 'touch')
        setHovered(true); }} onpointerleave={() => { setHovered(false); }} onfocusincapture={() => { setFocused(true); }} onfocusoutcapture={(event) => {
            if (!event.currentTarget.contains(event.relatedTarget))
                setFocused(false);
        }}><Tooltip label={labels.out} side={"top"}>{#snippet children(attach,anchorEvents)}<span class={css.controlAnchor} use:attach {...anchorEvents({})}><Button size={"sm"} className={css.zoomButton} aria-label={labels.out} disabled={displayZoom <= DOCUMENT_ZOOM.minimum} onMouseDown={(event) => { event.preventDefault(); }} onClick={() => { onZoom(steppedZoom(displayZoom, -1)); }}><svg width={"14"} height={"14"} viewBox={"0 0 16 16"} aria-hidden={"true"}><path d={"M2 8h12"} fill={"none"} stroke={"currentColor"} stroke-width={"1.5"}></path></svg></Button></span>{/snippet}</Tooltip><Menu open={open} side={"top"} align={"start"} portal={true} compact={true} listClassName={css.zoomMenu} items={items} selectedId={selectedId} onClose={() => { setOpen(false); }} onSelect={(selected) => {
            setOpen(false);
            if (selected === 'fit')
                fit?.onSelect();
            else
                onZoom(Number(selected));
        }}>{#snippet anchor()}<Button size={"sm"} className={css.percent} aria-label={labels.menu} aria-expanded={open} onMouseDown={(event) => { event.preventDefault(); }} onClick={() => { setOpen(value => !value); }}><span>{labels.value(Math.round(displayZoom * 100))}</span><IconChevronDownOutlineRegular size={12}></IconChevronDownOutlineRegular></Button>{/snippet}</Menu><Tooltip label={labels.into} side={"top"}>{#snippet children(attach,anchorEvents)}<span class={css.controlAnchor} use:attach {...anchorEvents({})}><Button size={"sm"} className={css.zoomButton} aria-label={labels.into} disabled={displayZoom >= DOCUMENT_ZOOM.maximum} onMouseDown={(event) => { event.preventDefault(); }} onClick={() => { onZoom(steppedZoom(displayZoom, 1)); }}><IconPlusOutlineRegular size={14}></IconPlusOutlineRegular></Button></span>{/snippet}</Tooltip></div>
