<script module>
function syncSpinner(element) {
    if (element === null)
        return;
    pinSpinner(element);
    element.addEventListener('animationstart', () => { pinSpinner(element); });
}
function pinSpinner(element) {
    const spinner = element;
    for (const animation of spinner.getAnimations?.({ subtree: true }) ?? [])
        animation.startTime = 0;
}
</script>
<script>
import {nativeControlProps,primaryClick} from "./control-dom.js";
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/StateDot.module.css";
import {controlRef} from "./control-dom.js";
import { IconCheckOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
let { state, size, className, appearance = 'dot' } = $props();
let edge = $derived(size ?? (state === 'ongoing' ? 14 : 10));

</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
{#if state === 'ongoing'}<svg {@attach controlRef(syncSpinner)} class={clsx(css.spinner, className)} data-state={"ongoing"} width={edge} height={edge} viewBox={"0 0 24 24"} aria-hidden={"true"}><g class={css.spinnerMotion}><circle class={css.spinnerTrack} cx={"12"} cy={"12"} r={"9.5"}></circle><circle class={css.spinnerArc} cx={"12"} cy={"12"} r={"9.5"}></circle></g></svg>{:else}<span class={clsx(appearance === 'step' ? css.step : css.dot, className)} data-state={state} style={nativeControlProps({style:{ width: edge, height: edge }}).style} aria-hidden={"true"}>{#if appearance === 'step' && state === 'done'}<IconCheckOutlineRegular size={edge - 2}></IconCheckOutlineRegular>{/if}</span>{/if}
