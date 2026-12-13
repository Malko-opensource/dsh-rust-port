<script>
import Button from "../primitives/Button.svelte";
import Tooltip from "../primitives/Tooltip.svelte";
import {nativeControlProps} from "../primitives/control-dom.js";
import IconEllipsisOutlineRegular from "../ported/packages/client/ui-primitives/src/client/icons/components/IconEllipsisOutlineRegular.svelte";
import css from "../ported/packages/client/ui-context-menu/src/client/Button.module.css";
let { target, label, size, opener, useOpener, useRegisteredKinds, toggle } = $props();
const ownId = $props.id();
let id = $derived(opener ?? ownId);
let expanded = $derived(useOpener(opener => opener === id));
let available = $derived(useRegisteredKinds(kinds => kinds.includes(target.kind)));
let attributes = $derived({
        'data-context-menu-trigger': '',
        'aria-label': label,
        'aria-haspopup': 'menu',
        'aria-expanded': expanded,
        onPointerDown: (event) => { event.stopPropagation(); },
        onClick: (event) => {
            event.stopPropagation();
            event.currentTarget.focus({ preventScroll: true });
            const rect = event.currentTarget.getBoundingClientRect();
            toggle(id, target, { x: rect.left, y: rect.bottom });
        },
    });
</script>
{#if available}{#if size !== 'sm'}<button {...nativeControlProps(attributes ?? {})} class={size === 'row' ? css.row : undefined} type={"button"}><IconEllipsisOutlineRegular></IconEllipsisOutlineRegular></button>{:else}<Tooltip label={label} side={"bottom"} align={"end"} portal={true}>{#snippet children(attach,anchorEvents)}<Button {attach} {...nativeControlProps(attributes)} size={"sm"} className={css.toolbar} {...anchorEvents(nativeControlProps(attributes))}>{#snippet icon()}<IconEllipsisOutlineRegular></IconEllipsisOutlineRegular>{/snippet}</Button>{/snippet}</Tooltip>{/if}{/if}
