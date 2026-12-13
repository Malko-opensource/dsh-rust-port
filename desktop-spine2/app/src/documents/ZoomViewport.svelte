<script module>
export {fitWidthZoom,zoomSurfaceClass} from "./zoom-geometry.js";
</script>
<script>
import ZoomControls from "./ZoomControls.svelte";
import {FIT_WIDTH} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/zoom/types.js";
import {DOCUMENT_ZOOM} from "../ported/packages/client/ui-primitives/src/client/document-zoom.ts";
import {pointerAnchor} from "./zoom-geometry.js";
import {fitWidthZoom} from "./zoom-geometry.js";
import {CONTROLS_HIDE_DELAY_MS} from "./zoom-geometry.js";
import {CONTROLS_REVEAL_HEIGHT_PX} from "./zoom-geometry.js";
import {PINCH_SETTLE_DELAY_MS} from "./zoom-geometry.js";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/zoom/ZoomViewport.module.css";
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import {nativeControlProps} from "../primitives/control-dom.js";
import {controlRef} from "../primitives/control-dom.js";
let props = $props();
let viewportWidth = $state.raw(untrack(() => 0));
function setViewportWidth(next){viewportWidth=typeof next==="function"?next(viewportWidth):next;}
let controlsVisible = $state.raw(untrack(() => false));
function setControlsVisible(next){controlsVisible=typeof next==="function"?next(controlsVisible):next;}
let fitZoom = $derived(fitWidthZoom(viewportWidth, props.intrinsicWidth, props.horizontalInset));
let zoom = $derived(props.preference.kind === 'fit-width' ? fitZoom : props.preference.scale);
let zoomRefValue = $state.raw(untrack(() => zoom));
const zoomRef = {get current(){return zoomRefValue;},set current(next){zoomRefValue=next;}};
let modeRefValue = $state.raw(untrack(() => props.preference.kind));
const modeRef = {get current(){return modeRefValue;},set current(next){modeRefValue=next;}};
const frame = popupRef(untrack(() => null));
const scrollport = popupRef(untrack(() => null));
const controls = popupRef(untrack(() => null));
const pinchTimer = popupRef(untrack(() => undefined));
const controlsHideTimer = popupRef(untrack(() => undefined));
const pointerInRevealZone = popupRef(untrack(() => false));
const controlsActive = popupRef(untrack(() => false));
let clearControlsHide = $derived.by(() => {  return untrack(() => ((controlsHideTimer) => () => {
        clearTimeout(controlsHideTimer.current);
        controlsHideTimer.current = undefined;
    })(controlsHideTimer)); });
let showControls = $derived.by(() => { void (clearControlsHide); return untrack(() => ((clearControlsHide, setControlsVisible) => () => {
        clearControlsHide();
        setControlsVisible(true);
    })(clearControlsHide, setControlsVisible)); });
let scheduleControlsHide = $derived.by(() => { void (clearControlsHide); return untrack(() => ((clearControlsHide, pointerInRevealZone, controlsActive, pinchTimer, controlsHideTimer, setControlsVisible) => () => {
        clearControlsHide();
        if (pointerInRevealZone.current || controlsActive.current || pinchTimer.current !== undefined)
            return;
        controlsHideTimer.current = setTimeout(() => {
            controlsHideTimer.current = undefined;
            setControlsVisible(false);
        }, CONTROLS_HIDE_DELAY_MS);
    })(clearControlsHide, pointerInRevealZone, controlsActive, pinchTimer, controlsHideTimer, setControlsVisible)); });
let handleControlsActive = $derived.by(() => { void (scheduleControlsHide); void (showControls); return untrack(() => ((controlsActive, showControls, scheduleControlsHide) => (active) => {
        controlsActive.current = active;
        if (active)
            showControls();
        else
            scheduleControlsHide();
    })(controlsActive, showControls, scheduleControlsHide)); });
let handlePointerMove = $derived.by(() => { void (scheduleControlsHide); void (showControls); return untrack(() => ((pointerInRevealZone, showControls, scheduleControlsHide) => (event) => {
        const inRevealZone = event.pointerType === 'mouse'
            && event.clientY >= event.currentTarget.getBoundingClientRect().bottom - CONTROLS_REVEAL_HEIGHT_PX;
        pointerInRevealZone.current = inRevealZone;
        if (inRevealZone)
            showControls();
        else
            scheduleControlsHide();
    })(pointerInRevealZone, showControls, scheduleControlsHide)); });
let handlePointerLeave = $derived.by(() => { void (scheduleControlsHide); return untrack(() => ((pointerInRevealZone, scheduleControlsHide) => () => {
        pointerInRevealZone.current = false;
        scheduleControlsHide();
    })(pointerInRevealZone, scheduleControlsHide)); });
let attachFrame = $derived.by(() => {  return untrack(() => ((frame, zoomRef) => (node) => {
        frame.current = node;
        node?.style.setProperty('--document-zoom', String(zoomRef.current));
    })(frame, zoomRef)); });
let attachScrollport = $derived.by(() => { void (props.scrollportRef); return untrack(() => ((scrollport, props) => (node) => {
        scrollport.current = node;
        props.scrollportRef(node);
    })(scrollport, {scrollportRef:props.scrollportRef})); });
let showZoom = $derived.by(() => {  return untrack(() => ((scrollport, zoomRef, modeRef, frame, controls) => (next, clientX, clientY) => {
        const node = scrollport.current;
        const previous = zoomRef.current;
        next = Math.min(DOCUMENT_ZOOM.maximum, Math.max(DOCUMENT_ZOOM.minimum, next));
        if (next === previous)
            return previous;
        const bounds = node.getBoundingClientRect();
        const x = clientX === undefined ? node.clientWidth / 2 : clientX - bounds.left;
        const y = clientY === undefined ? node.clientHeight / 2 : clientY - bounds.top;
        const anchor = pointerAnchor(bounds.left + x, bounds.top + y);
        const previousScrollLeft = node.scrollLeft;
        const previousScrollTop = node.scrollTop;
        const ratio = next / previous;
        zoomRef.current = next;
        modeRef.current = 'fixed';
        frame.current?.setAttribute('data-document-zoom-mode', 'fixed');
        frame.current?.style.setProperty('--document-zoom', String(next));
        controls.current?.showZoom(next);
        if (anchor === undefined) {
            node.scrollLeft = (previousScrollLeft + x) * ratio - x;
            node.scrollTop = (previousScrollTop + y) * ratio - y;
        }
        else {
            const nextBounds = anchor.surface.getBoundingClientRect();
            node.scrollLeft += nextBounds.left + anchor.x * ratio - anchor.clientX;
            node.scrollTop += nextBounds.top + anchor.y * ratio - anchor.clientY;
        }
        return next;
    })(scrollport, zoomRef, modeRef, frame, controls)); });
let setZoom = $derived.by(() => { void (props.onPreference); void (showZoom); return untrack(() => ((pinchTimer, showZoom, props) => (next) => {
        clearTimeout(pinchTimer.current);
        pinchTimer.current = undefined;
        props.onPreference({ kind: 'fixed', scale: showZoom(next) });
    })(pinchTimer, showZoom, {onPreference:props.onPreference})); });
let fitWidth = $derived.by(() => { void (fitZoom); void (props.onPreference); return untrack(() => ((pinchTimer, frame, zoomRef, fitZoom, modeRef, controls, props) => () => {
        clearTimeout(pinchTimer.current);
        pinchTimer.current = undefined;
        const node = frame.current;
        zoomRef.current = fitZoom;
        modeRef.current = 'fit-width';
        node?.setAttribute('data-document-zoom-mode', 'fit-width');
        node?.style.setProperty('--document-zoom', String(fitZoom));
        controls.current?.showZoom(fitZoom);
        props.onPreference(FIT_WIDTH);
    })(pinchTimer, frame, zoomRef, fitZoom, modeRef, controls, {onPreference:props.onPreference})); });
$effect(() => {  return untrack(() => (((scrollport, setViewportWidth) => () => {
        const node = scrollport.current;
        const measure = () => { setViewportWidth(node.clientWidth); };
        measure();
        if (typeof ResizeObserver === 'undefined')
            return;
        const observer = new ResizeObserver(measure);
        observer.observe(node);
        return () => { observer.disconnect(); };
    })(scrollport, setViewportWidth))()); });
let effectInput29_0 = $derived(props.onRenderZoom);
let effectInput30_1 = $derived(props.preference.kind);
let effectInput31_2 = $derived(zoom);
$effect(() => { void effectInput29_0; void effectInput30_1; void effectInput31_2; return untrack(() => (((pinchTimer, zoomRef, zoom, modeRef, frame, controls, props) => () => {
        if (pinchTimer.current !== undefined)
            return;
        zoomRef.current = zoom;
        modeRef.current = props.preference.kind;
        frame.current?.setAttribute('data-document-zoom-mode', props.preference.kind);
        frame.current?.style.setProperty('--document-zoom', String(zoom));
        controls.current?.showZoom(zoom);
        props.onRenderZoom?.(zoom);
    })(pinchTimer, zoomRef, zoom, modeRef, frame, controls, {preference:props.preference, onRenderZoom:props.onRenderZoom}))()); });
let effectInput33_0 = $derived(clearControlsHide);
let effectInput34_1 = $derived(props.onPreference);
let effectInput35_2 = $derived(props.signal);
let effectInput36_3 = $derived(scheduleControlsHide);
let effectInput37_4 = $derived(showControls);
let effectInput38_5 = $derived(showZoom);
$effect(() => { void effectInput33_0; void effectInput34_1; void effectInput35_2; void effectInput36_3; void effectInput37_4; void effectInput38_5; return untrack(() => (((scrollport, pinchTimer, clearControlsHide, showControls, showZoom, zoomRef, scheduleControlsHide, props) => () => {
        const node = scrollport.current;
        const clearPendingPinch = () => {
            clearTimeout(pinchTimer.current);
            pinchTimer.current = undefined;
            clearControlsHide();
        };
        const wheel = (event) => {
            if (!event.ctrlKey || props.signal.aborted)
                return;
            event.preventDefault();
            showControls();
            const unit = event.deltaMode === WheelEvent.DOM_DELTA_LINE ? 16
                : event.deltaMode === WheelEvent.DOM_DELTA_PAGE ? node.clientHeight : 1;
            const delta = Math.max(-40, Math.min(40, event.deltaY * unit));
            showZoom(zoomRef.current * Math.exp(-delta * 0.01), event.clientX, event.clientY);
            clearTimeout(pinchTimer.current);
            pinchTimer.current = setTimeout(() => {
                pinchTimer.current = undefined;
                props.onPreference({ kind: 'fixed', scale: zoomRef.current });
                scheduleControlsHide();
            }, PINCH_SETTLE_DELAY_MS);
        };
        node.addEventListener('wheel', wheel, { passive: false });
        props.signal.addEventListener('abort', clearPendingPinch, { once: true });
        return () => {
            node.removeEventListener('wheel', wheel);
            props.signal.removeEventListener('abort', clearPendingPinch);
            clearPendingPinch();
        };
    })(scrollport, pinchTimer, clearControlsHide, showControls, showZoom, zoomRef, scheduleControlsHide, {signal:props.signal, onPreference:props.onPreference}))()); });

</script>

<!-- svelte-ignore a11y_no_static_element_interactions (Pointer movement tracks proximity to the floating controls.) -->
<section {@attach controlRef(attachFrame)} class={css.frame} data-document-zoom-frame={true} data-document-zoom-mode={modeRef.current} style={nativeControlProps({style:{ '--document-zoom': zoomRef.current,
            '--document-zoom-reveal-height': `${String(CONTROLS_REVEAL_HEIGHT_PX)}px` }}).style} onpointermove={handlePointerMove} onpointerleave={handlePointerLeave}><div {@attach controlRef(attachScrollport)} class={css.scrollport} data-document-zoom-scrollport={true}>{@render props.children?.()}</div><div class={css.revealZone} data-document-zoom-reveal-zone={true} aria-hidden={"true"}></div>{#if props.intrinsicWidth !== undefined}<ZoomControls bind:this={controls.current} zoom={zoomRef.current} fit={{ label: props.labels.fitWidth, selected: modeRef.current === 'fit-width', onSelect: fitWidth }} labels={props.labels} visible={controlsVisible} onZoom={setZoom} onActiveChange={handleControlsActive}></ZoomControls>{/if}</section>
