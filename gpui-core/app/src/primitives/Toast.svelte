<script module>
const HOLD_MS = 3000;
const FADE_MS = 1000;
</script>
<script>
import {nativeControlProps,primaryClick} from "./control-dom.js";
import css from "../ported/packages/client/ui-primitives/src/client/Toast.module.css";
import {untrack} from "svelte";
import {popupRef,createBodyPortal} from "./popup-dom.svelte.js";
import { IconCheckCircleOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
let { text, icon, tone, anchor, holdMs = HOLD_MS, actions, onDone } = $props();
const latestOnDone={get current(){return onDone;}};
let hookInput0 = $derived(holdMs);
$effect(() => { void hookInput0; return untrack(() => {
        const timer = setTimeout(() => { latestOnDone.current(); }, holdMs + FADE_MS);
        return () => { clearTimeout(timer); };
    }); });
let left = $state.raw(null);
function setLeft(next) { left = typeof next==="function" ? next(left) : next; }
let hookInput1 = $derived(anchor);
$effect(() => { void hookInput1; return untrack(() => {
        if (anchor == null)
            return;
        const measure = () => {
            const rect = anchor.getBoundingClientRect();
            setLeft(rect.left + rect.width / 2);
        };
        measure();
        window.addEventListener('resize', measure);
        return () => { window.removeEventListener('resize', measure); };
    }); });
const bodyPortal=createBodyPortal();
</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
<div class={css.toast} role={"alert"} style={nativeControlProps({style:{
            ...left === null ? {} : { left },
            '--dsh-toast-hold': `${String(holdMs)}ms`,
        }}).style} use:bodyPortal>{#if tone === 'success'}<span class={`${css.icon} ${css.success}`} aria-hidden={true}><IconCheckCircleOutlineRegular></IconCheckCircleOutlineRegular></span>{:else}{#if icon !== undefined}<span class={css.icon} aria-hidden={true}>{@render renderValue(icon)}</span>{/if}{/if}<span class={css.text}>{@render renderValue(text)}{#each (actions ?? []) as action (action.label)}{@render renderValue(action.prefix)}<button type={"button"} class={css.action} onclick={primaryClick(action.onClick)}>{@render renderValue(action.label)}</button>{/each}</span></div>
