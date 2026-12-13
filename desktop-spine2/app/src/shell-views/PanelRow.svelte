<script module>
function officialEntry(id) {
    if (id === 'plugins')
        return 'plugin';
    return id === 'schedules' ? 'cron' : undefined;
}
</script>
<script>
import clsx from "clsx";
import {focusWithoutRing} from "../ported/packages/client/ui-primitives/src/client/focus.ts";
import css from "../ported/packages/client/ui-sidebar/src/client/SidebarRoot.module.css";
import Tooltip from "../primitives/Tooltip.svelte";
import FactoryOutlet from "../FactoryOutlet.svelte";
import {IconPinFillRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {primaryClick} from "../primitives/control-dom.js";
let { id, label, wide, unpinLabel, unpinTooltip, canUnpin, usePanelInfo, selectPanel, setPinned, trackEntryClick, renderFactorySlot, }=$props();
let active = $derived(usePanelInfo(info => info.activePanelId === id));
const trailing = $props.id();

</script>

<div class={clsx(css.panelEntry, wide && css.panelEntryWide, active && css.panelEntryActive)}><Tooltip label={label} delayMs={500} disabled={wide}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.panelRow} aria-label={label} aria-current={active ? 'page' : undefined} use:attach {...anchorEvents({"aria-describedby": trailing, "onclick": primaryClick(() => {
            const entry = officialEntry(id);
            if (entry !== undefined)
                trackEntryClick({ menu_name: entry, position: 'sidebar' });
            selectPanel(id);
        })})}><span class={css.panelGlyph} aria-hidden={"true"}><FactoryOutlet request={renderFactorySlot('sidebar.panel.icon', { id, size: wide ? 16 : 18, active })} /></span>{#if wide}<span class={clsx(css.panelTitle, css.wide)}>{label}</span>{/if}<span id={trailing} class={css.panelTrailing}><FactoryOutlet request={renderFactorySlot('sidebar.panel.trailing', { id, wide, active })} /></span></button>{/snippet}</Tooltip>{#if wide && canUnpin}<Tooltip label={unpinTooltip} side={"bottom"} align={"end"} delayMs={500} portal={true}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.panelUnpin} aria-label={unpinLabel} use:attach {...anchorEvents({"onclick": primaryClick((event) => {
                const navigation = event.currentTarget.closest('nav');
                const more = navigation.querySelector('button[aria-haspopup="menu"]');
                focusWithoutRing(more);
                setPinned(id, false);
            })})}><IconPinFillRegular size={14}></IconPinFillRegular></button>{/snippet}</Tooltip>{/if}</div>
