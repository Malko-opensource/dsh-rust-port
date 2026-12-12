<script module>
function anchors(submenu, hidden) {
    return { '--dsh-submenu-parent': submenu.parentAnchor, ...hidden ? { visibility: 'hidden' } : {} };
}
</script>
<script>
import {nativeControlProps,primaryClick} from "./control-dom.js";
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/Menu.module.css";
import {menuIconColumns} from "../menu-columns.js";
import {menuHoverAllowed} from "../menu-hooks.svelte.js";
import MenuSurface from "./MenuSurface.svelte";
import MenuRow from "./MenuRow.svelte";
import { IconChevronLeftOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import MenuDecoration from "./MenuDecoration.svelte";
let { entry, submenu, compact, dense, contextual, backLabel, onSelect, onClose, afterSelection , enterPortal, leavePortal } = $props();
let columns = $derived(menuIconColumns(entry.submenu, contextual));

</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
<MenuSurface bind:element={submenu.panelRef.current} compact={compact} className={clsx(css.submenu, css.scrollable, dense && css.denseList, compact && css.compactList)} style={nativeControlProps({style:anchors(submenu, submenu.hidden)}).style} visibility={(anchors(submenu, submenu.hidden))?.visibility} data-submenu-layout={submenu.measured ? submenu.page ? 'page' : 'side' : undefined} data-contextual={contextual ? '' : undefined} role={"menu"} oncontextmenu={contextual ? (event) => { event.preventDefault(); event.stopPropagation(); onClose(); } : undefined} onclick={primaryClick((event) => { event.stopPropagation(); afterSelection(); })} portal={true} onpointerenter={event => { (submenu.cancelClose)?.(event); enterPortal?.(event); }} onpointerleave={event => { ((event) => { if (menuHoverAllowed(event))
        submenu.leave(); })?.(event); leavePortal?.(event); }}>{#if submenu.page}<MenuRow data-menu-back={""} onClick={submenu.returnToParent}>{#snippet icon()}<IconChevronLeftOutlineRegular className={css.check}></IconChevronLeftOutlineRegular>{/snippet}{@render renderValue(backLabel)}</MenuRow><div class={css.separator} role={"separator"}></div>{/if}<div class={css.viewport} role={"presentation"}>{#each entry.submenu as sub (sub.id)}{#if 'type' in sub}<MenuDecoration entry={sub}/>{:else}<MenuRow icon={sub.icon} reserveIcon={columns.has(sub)} disabled={sub.disabled} danger={sub.danger} shortcut={sub.shortcut} onClick={() => { onSelect?.(sub.id); }}>{@render renderValue(sub.label)}</MenuRow>{/if}{/each}</div></MenuSurface>
