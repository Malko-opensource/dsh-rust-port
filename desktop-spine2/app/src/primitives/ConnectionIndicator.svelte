<script module>
const EXIT_MS = 150;
</script>
<script>
import {nativeControlProps,primaryClick} from "./control-dom.js";
import css from "../ported/packages/client/ui-primitives/src/client/ConnectionIndicator.module.css";
import {untrack} from "svelte";
import StateDot from "./StateDot.svelte";
import { IconRefreshOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import { IconCheckOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
// The prop is renamed locally: a binding named `state` turns `$state` into a store subscription.
let { state: connection, disconnectedLabel, connectingLabel, recoveredLabel, reconnectActionLabel, restartActionLabel, onReconnect, } = $props();
let rendered = $state.raw(untrack(() => connection));
function setRendered(next) { rendered = typeof next==="function" ? next(rendered) : next; }
let leaving = $derived(connection === undefined && rendered !== undefined);
let hookInput0 = $derived(connection);
let hookInput1 = $derived(rendered);
$effect(() => { void hookInput0; void hookInput1; return untrack(() => {
        if (connection !== undefined) {
            setRendered(connection);
            return;
        }
        if (rendered === undefined)
            return;
        const timeout = window.setTimeout(() => { setRendered(undefined); }, EXIT_MS);
        return () => { window.clearTimeout(timeout); };
    }); });
let leavingClass = $derived(leaving ? ` ${css.leaving}` : '');
let connecting = $derived(rendered === 'connecting');

</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
{#if rendered === undefined}{:else}{#if rendered === 'recovered'}<div class={`${css.indicator} ${css.success}${leavingClass}`} role={"status"} aria-label={recoveredLabel}><span class={css.icon} aria-hidden={"true"}><IconCheckOutlineRegular size={14}></IconCheckOutlineRegular></span><span class={css.label}>{recoveredLabel}</span></div>{:else}<button type={"button"} class={`${css.indicator} ${css.warning}${leavingClass}`} data-phase={rendered} aria-label={connecting ? restartActionLabel : reconnectActionLabel} onclick={primaryClick(onReconnect)}><span class={css.icon} aria-hidden={"true"}>{#if connecting}<StateDot state={"ongoing"}></StateDot>{:else}<IconRefreshOutlineRegular size={14}></IconRefreshOutlineRegular>{/if}</span><span class={css.label}>{#if connecting}{connectingLabel}<span class={css.dots} aria-hidden={"true"}><span>{"."}</span><span class={css.secondDot}>{"."}</span><span class={css.thirdDot}>{"."}</span></span>{:else}{disconnectedLabel}{/if}</span></button>{/if}{/if}
