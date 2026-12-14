<script>
import {untrack} from "svelte";
import {writeClipboard} from "../ported/packages/client/ui-primitives/src/client/clipboard.ts";
import {IconCheckOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconCopyOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {primaryClick} from "../primitives/control-dom.js";
import css from "../ported/packages/client/ui-trajectory/src/client/TrajectoryTable.module.css";
let { text, label, t } = $props();
let state = $state.raw('idle');
function setState(next) { state = typeof next==="function" ? next(state) : next; }
let hookInput0 = $derived(state);
$effect(() => { void hookInput0; return untrack(() => {
        if (state === 'idle')
            return;
        const timer = setTimeout(() => { setState('idle'); }, 1_500);
        return () => { clearTimeout(timer); };
    }); });
let title = $derived(state === 'idle' ? label : t(state === 'copied' ? 'copied' : 'copy.failed'));
</script>
<button type={"button"} class={css.programAction} data-state={state} aria-label={title} title={title} onclick={primaryClick(() => { void writeClipboard(text).then((ok) => { setState(ok ? 'copied' : 'failed'); }); })}>{#if state === 'copied'}<IconCheckOutlineRegular size={12}></IconCheckOutlineRegular>{:else}<IconCopyOutlineRegular size={12}></IconCopyOutlineRegular>{/if}</button>
