import {untrack} from "svelte";
import {popupRef} from "./popup-dom.svelte.js";
const MIN_REVEAL_PX = 8;
const PX_PER_MS = 0.03;
function travel(text) {
    if (text.dataset.marquee !== undefined)
        return;
    const range = text.scrollWidth - text.clientWidth;
    if (range <= MIN_REVEAL_PX)
        return;
    text.style.setProperty('--dsh-marquee-range', `${range}px`);
    text.style.setProperty('--dsh-marquee-duration', `${Math.round(range / PX_PER_MS)}ms`);
    text.dataset.marquee = '';
}
function rest(text) {
    delete text.dataset.marquee;
    text.style.removeProperty('--dsh-marquee-range');
    text.style.removeProperty('--dsh-marquee-duration');
}
export {};

export function useHoverMarquee(text,options={}) {
const hold=$derived.by(()=>{const {hold=false}=options;return hold;});
const hovered = popupRef(false);
const held = popupRef(hold);
const sync = () => {
        const element = text.current;
        if (element === null)
            return;
        if (hovered.current || held.current)
            travel(element);
        else
            rest(element);
    };
let hookInput0 = $derived(hold);
let hookInput1 = $derived(sync);
$effect(() => { void hookInput0; void hookInput1; return untrack(() => {
        held.current = hold;
        sync();
    }); });
return (() => ({
        onPointerEnter: (event) => {
            if (event.pointerType === 'touch')
                return;
            hovered.current = true;
            sync();
        },
        onPointerLeave: () => {
            hovered.current = false;
            sync();
        },
    }))();
}
