<script>
import css from "../ported/packages/client/ui-sidebar/src/client/SidebarRoot.module.css";
import ForwardSlot from "../ForwardSlot.svelte";
import clsx from "clsx";
import Menu from "../primitives/Menu.svelte";
import Tooltip from "../primitives/Tooltip.svelte";
import {IconAppsAddOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {primaryClick} from "../primitives/control-dom.js";
let { wide, label, entries, onOpen, onPinnedChange, trackEntryClick, renderSlot } = $props();
let open = $state.raw(false);
function setOpen(next) { open = typeof next === "function" ? next(open) : next; }
let menuRender = $derived.by(() => {
  void open; void wide; void label; void entries; void onOpen; void onPinnedChange; void trackEntryClick; void renderSlot;
  const onDismiss = () => { setOpen(false); };
  return {close: onDismiss, request: renderSlot('sidebar.panellist.actions', { entries, onOpen, onPinnedChange, onDismiss })};
});
$effect.pre(() => { void menuRender; });
</script>
<Menu open={open} onClose={menuRender.close} portal={true} autoFocus={true} className={css.moreAnchor} listClassName={css.moreMenu}>{#snippet anchor()}<Tooltip label={label} delayMs={500} disabled={wide}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.panelRow} aria-label={label} aria-haspopup={"menu"} aria-expanded={open} use:attach {...anchorEvents({"onclick": primaryClick(() => {
                trackEntryClick({ menu_name: 'more', position: 'sidebar' });
                setOpen(value => !value);
            })})}><span class={css.panelGlyph} aria-hidden={"true"}><IconAppsAddOutlineRegular size={wide ? 16 : 18}></IconAppsAddOutlineRegular></span>{#if wide}<span class={clsx(css.panelTitle, css.wide)}>{label}</span>{/if}</button>{/snippet}</Tooltip>{/snippet}<ForwardSlot request={menuRender.request}/></Menu>
