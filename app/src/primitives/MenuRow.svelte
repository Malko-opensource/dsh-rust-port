<script>
import {nativeControlProps,primaryClick} from "./control-dom.js";
import ForwardSlot from "../ForwardSlot.svelte";
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/Menu.module.css";
import Tooltip from "./Tooltip.svelte";
import ShortcutKeys from "./ShortcutKeys.svelte";
import { IconCheckOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import { IconChevronRightOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
let { children, icon, shortcut, current, disabled = false, disabledReason, danger, separatorBefore, selected, selection = 'check', reserveIcon, decorativeIcon = true, wrapperProps, ...button } = $props();
const reasonId = $props.id();
let explained = $derived(disabled && disabledReason !== undefined);

</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
<div {...nativeControlProps(wrapperProps ?? {})} class={css.itemWrap}>{#if separatorBefore}<div class={css.separator} role={"separator"}></div>{/if}<Tooltip label={disabledReason ?? ''} disabled={!explained} side={"bottom"} delayMs={500} maxWidth={300} portal={true}>{#snippet children(attach,anchorEvents)}<button {...nativeControlProps(button ?? {})} type={"button"} role={"menuitem"} class={clsx(css.item, selected && (selection === 'fill' ? css.selectedFill : css.selected), danger && css.danger)} disabled={disabled && !explained} aria-disabled={explained || undefined} aria-keyshortcuts={shortcut?.aria} aria-current={current === true ? 'page' : undefined} use:attach {...anchorEvents({...nativeControlProps(button ?? {}), "aria-describedby": explained ? reasonId : undefined, "onclick": primaryClick(explained ? undefined : button.onClick)})}>{#if (icon !== undefined || reserveIcon)}<span aria-hidden={decorativeIcon || undefined} class={css.itemIcon}>{#if icon?.slotKey}<ForwardSlot request={icon} />{:else}{@render renderValue(icon)}{/if}</span>{/if}<span class={css.itemLabel}>{@render renderValue(children)}</span>{#if shortcut !== undefined}<span aria-hidden={"true"} class={css.shortcut}><ShortcutKeys keys={shortcut.keys} className={css.shortcutKeys}></ShortcutKeys></span>{/if}{#if selected && selection === 'check'}<IconCheckOutlineRegular className={css.check}></IconCheckOutlineRegular>{/if}{#if button['aria-haspopup'] === 'menu'}<IconChevronRightOutlineRegular aria-hidden={"true"} className={css.check}></IconChevronRightOutlineRegular>{/if}</button>{/snippet}</Tooltip>{#if explained}<span id={reasonId} hidden={true}>{@render renderValue(disabledReason)}</span>{/if}</div>
