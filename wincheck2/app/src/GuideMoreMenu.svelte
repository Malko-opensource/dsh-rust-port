<script>
import css from "./ported/packages/client/ui-sidebar-right/src/client/tabs/guide/GuideBody.module.css";
import ForwardSlot from "./ForwardSlot.svelte";
import {GuideMoreMenuEntryTextMarkup} from "./projected-ui/packages/client/ui-sidebar-right/src/client/tabs/guide/GuideBody/mounted.js";
import Menu from "./primitives/Menu.svelte";
import GuideMoreIcon from "./translated/port_guidemoreicon_bd12eafa52ac/GuideMoreIcon.svelte";
import {primaryClick} from "./primitives/control-dom.js";
let { label, entries, onOpen, onPinnedChange, renderSlot } = $props();
let open = $state.raw(false);
function setOpen(next) { open = typeof next === "function" ? next(open) : next; }
let menuRender = $derived.by(() => {
  void open; void label; void entries; void onOpen; void onPinnedChange; void renderSlot;
  const onDismiss = () => { setOpen(false); };
  return {close: onDismiss, request: renderSlot('sidebar.right.tab.guide.actions', { entries, onOpen, onPinnedChange, onDismiss })};
});
$effect.pre(() => { void menuRender; });
</script>
<Menu open={open} onClose={menuRender.close} portal={true} autoFocus={true} minWidthFromAnchor={true} align={"end"} className={css.moreAnchor} listClassName={css.moreMenu}>{#snippet anchor()}<button type={"button"} class={css.entry} aria-label={label} aria-haspopup={"menu"} aria-expanded={open} onclick={primaryClick(() => { setOpen(value => !value); })}><span class={css.entryIcon}><GuideMoreIcon></GuideMoreIcon></span><GuideMoreMenuEntryTextMarkup value0={label}/></button>{/snippet}<ForwardSlot request={menuRender.request}/></Menu>
