<script>
import {nativeControlProps} from "../primitives/control-dom.js";
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import css from "../ported/packages/client/ui-layout/src/client/AppFrame.module.css";
let props=$props();
let dragging = $state.raw(false);
function setDragging(next) { dragging = typeof next==="function" ? next(dragging) : next; }
const origin = popupRef(0);
const latest = popupRef(0);
const frame = popupRef(null);
const capture = popupRef(null);
const callbacks = {get current(){return { onStart: props.onStart, onDrag: props.onDrag, onEnd: props.onEnd };}};
const endDrag = () => {
        const active = capture.current;
        if (active === null)
            return;
        capture.current = null;
        if (frame.current !== null) {
            cancelAnimationFrame(frame.current);
            frame.current = null;
        }
        if (active.element.hasPointerCapture(active.id))
            active.element.releasePointerCapture(active.id);
        setDragging(false);
        callbacks.current.onEnd();
    };
let hookInput0 = $derived(endDrag);
$effect(() => { void hookInput0; return untrack(() => endDrag); });
const onPointerDown = (e) => {
        if (e.button !== 0 || capture.current !== null)
            return;
        e.preventDefault();
        e.currentTarget.setPointerCapture(e.pointerId);
        capture.current = { element: e.currentTarget, id: e.pointerId };
        origin.current = e.clientX;
        latest.current = e.clientX;
        callbacks.current.onStart();
        setDragging(true);
    };
const onPointerMove = (e) => {
        if (capture.current?.id !== e.pointerId)
            return;
        latest.current = e.clientX;
        frame.current ??= requestAnimationFrame(() => {
            frame.current = null;
            callbacks.current.onDrag(latest.current - origin.current);
        });
    };
const onPointerUp = (e) => {
        if (capture.current?.id !== e.pointerId)
            return;
        callbacks.current.onDrag(e.clientX - origin.current);
        endDrag();
    };
const onPointerCancel = (e) => {
        if (capture.current?.id === e.pointerId)
            endDrag();
    };

</script>

<div class={css.handle} style={nativeControlProps({style:{ left: props.left }}).style} data-side={props.side} data-dragging={dragging || undefined} onpointerdown={onPointerDown} onpointermove={onPointerMove} onpointerup={onPointerUp} onpointercancel={onPointerCancel} onlostpointercapture={onPointerCancel}></div>
