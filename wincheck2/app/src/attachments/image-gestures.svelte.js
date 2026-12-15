import {untrack} from 'svelte';
import {popupRef} from '../primitives/popup-dom.svelte.js';
export function imageGestures(read){
let {fileDrag:actions,src,name,original,resourceAddress}=$derived(read());
let source = $derived.by(() => original === undefined
        ? { kind: 'url', url: src, name, mediaType: '', resourceAddress }
        : { kind: 'blob', blob: original, name, mediaType: original.type, resourceAddress });
const state = popupRef(undefined);
const dragged = popupRef(false);
const release = () => {
        const previous = state.current;
        state.current = undefined;
        previous?.abort.abort();
        previous?.prepared?.release();
    };
let hookInput0 = $derived(release);
let hookInput1 = $derived(source);
let hookInput2 = $derived(actions);
$effect(() => { void hookInput0; void hookInput1; void hookInput2; return untrack(() => release); });
const prepare = (image) => {
        if (src === '' || state.current !== undefined)
            return;
        const current = { abort: new AbortController(), failed: false };
        state.current = current;
        window.addEventListener('pointerup', (event) => {
            if (event.target !== image)
                release();
        }, { signal: current.abort.signal });
        window.addEventListener('blur', release, { once: true, signal: current.abort.signal });
        void actions.prepare(source, current.abort.signal).then((prepared) => {
            if (current.abort.signal.aborted)
                prepared.release();
            else
                current.prepared = prepared;
        }, (_error) => {
            current.failed = true;
        });
    };
const intent = (event) => {
        if (!event.defaultPrevented && event.currentTarget.draggable
            && (resourceAddress === undefined || event.type === 'pointerdown'))
            prepare(event.currentTarget);
    };
const onDragStart = (event) => {
        if (event.defaultPrevented || src === '')
            return;
        dragged.current = true;
        const current = state.current;
        if (current?.prepared !== undefined) {
            if (!current.prepared.start(event.dataTransfer, event.currentTarget)) {
                event.preventDefault();
                release();
            }
            return;
        }
        const url = new URL(src, location.href);
        if (original === undefined && (url.protocol === 'https:' || url.protocol === 'http:') && url.origin !== location.origin)
            return;
        event.preventDefault();
        if (current?.failed === true) {
            actions.reportFailure();
            release();
        }
        prepare(event.currentTarget);
    };
const onPointerDown = (event) => {
        dragged.current = false;
        if (event.button === 0)
            intent(event);
    };
const onPointerLeave = (event) => {
        if (event.buttons !== 1)
            release();
    };
const onClickCapture = (event) => {
        if (event.detail === 0) {
            dragged.current = false;
            return;
        }
        if (!dragged.current)
            return;
        event.preventDefault();
        event.stopPropagation();
        dragged.current = false;
    };
return { onPointerEnter: intent, onPointerDown, onPointerLeave, onDragStart, onDragEnd: release, onClickCapture };
}
