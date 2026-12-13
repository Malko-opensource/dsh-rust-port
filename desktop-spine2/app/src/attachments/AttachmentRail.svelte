<script>
import clsx from "clsx";
import {untrack} from "svelte";
import {popupRef,popupDomRef} from "../primitives/popup-dom.svelte.js";
import {IconChevronLeftOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconChevronRightOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {primaryClick} from "../primitives/control-dom.js";
import css from "../ported/packages/client/ui-attachment/src/AttachmentRail.module.css";
let { items, labels, renderItem }=$props();
const WHEEL_LINE_PX = 16;
function pageBehavior() {
    const matchMedia = window.matchMedia;
    return matchMedia?.('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth';
}
const railRef=popupDomRef();
const countRef = popupRef(null);
let edges = $state.raw({ left: false, right: false });
function setEdges(next) { edges = typeof next==="function" ? next(edges) : next; }
const updateEdges = () => {
        const el = railRef.current;
        if (el === null)
            return;
        const left = el.scrollLeft > 1;
        const right = el.scrollLeft < el.scrollWidth - el.clientWidth - 1;
        setEdges(prev => prev.left === left && prev.right === right ? prev : { left, right });
    };
let hookInput0 = $derived(items.length);
let hookInput1 = $derived(updateEdges);
$effect(() => { void hookInput0; void hookInput1; void railRef.current; return untrack(() => {
        const grew = countRef.current !== null && items.length > countRef.current;
        countRef.current = items.length;
        const el = railRef.current;
        if (el === null)
            return;
        if (grew)
            el.scrollLeft = el.scrollWidth - el.clientWidth;
        updateEdges();
    }); });
let hookInput2 = $derived(updateEdges);
$effect(() => { void hookInput2; void railRef.current; return untrack(() => {
        const el = railRef.current;
        if (el === null)
            return;
        let disconnect = () => { };
        if (typeof ResizeObserver !== 'undefined') {
            const observer = new ResizeObserver(updateEdges);
            observer.observe(el);
            disconnect = () => { observer.disconnect(); };
        }
        const onWheel = (event) => {
            if (event.deltaY === 0)
                return;
            const scale = event.deltaMode === WheelEvent.DOM_DELTA_LINE
                ? WHEEL_LINE_PX
                : event.deltaMode === WheelEvent.DOM_DELTA_PAGE ? el.clientWidth : 1;
            event.preventDefault();
            el.scrollBy({
                left: event.deltaX !== 0
                    ? event.deltaX * scale
                    : Math.sign(event.deltaY) * Math.min(Math.abs(event.deltaY) * scale, 60),
                behavior: 'auto',
            });
        };
        el.addEventListener('wheel', onWheel, { passive: false });
        return () => {
            disconnect();
            el.removeEventListener('wheel', onWheel);
        };
    }); });
const page = (direction) => {
        const el = railRef.current;
        if (el === null)
            return;
        el.scrollBy({ left: direction * Math.max(el.clientWidth - 64, 200), behavior: pageBehavior() });
    };
</script>
<div class={css.root}>{#if edges.left}<button type={"button"} class={clsx(css.arrow, css.arrowLeft)} aria-label={labels.scrollLeft} onclick={primaryClick(() => { page(-1); })}><IconChevronLeftOutlineRegular></IconChevronLeftOutlineRegular></button>{/if}<div bind:this={railRef.current} class={css.rail} role={"group"} aria-label={labels.group} onscroll={updateEdges}>{#each items as item (item.id)}<div class={css.item}>{@render renderItem(item)}</div>{/each}</div>{#if edges.right}<button type={"button"} class={clsx(css.arrow, css.arrowRight)} aria-label={labels.scrollRight} onclick={primaryClick(() => { page(1); })}><IconChevronRightOutlineRegular></IconChevronRightOutlineRegular></button>{/if}</div>
