<script>
import clsx from "clsx";
import css from "../../ported/packages/client/ui-settings-general/src/client/SettingsRoot.module.css";
import {popupDomRef} from "../../primitives/popup-dom.svelte.js";
import {attachModal} from "../../primitives/modal-layer.ts";
import {IconUserOutlineMedium} from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconDataOutlineMedium} from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconAgentPresetOutlineMedium} from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconPersonalizationOutlineMedium} from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconArchiveOutlineMedium} from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconRemoteConnectionOutlineMedium} from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconSettingsOutlineMedium} from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import ForwardSlot from "../../ForwardSlot.svelte";
import {IconCloseOutlineRegular} from "../../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import FactoryOutlet from "../../FactoryOutlet.svelte";
import {primaryClick} from "../../primitives/control-dom.js";
let { rows, renderSlot, renderFactorySlot, activeId, onSelect, onClose } = $props();
let active = $derived(rows.find(r => r.id === activeId)?.id ?? rows[0]?.id);
const titleId = $props.id();
const panel = popupDomRef();
$effect(() => { const element=panel.current; if(element) return attachModal(element, () => onClose()); });
</script>
{#snippet navIcon(id)}{#if id === 'account'}<IconUserOutlineMedium size={16}></IconUserOutlineMedium>{:else if id === 'models'}<IconDataOutlineMedium size={16}></IconDataOutlineMedium>{:else if id === 'agent-presets'}<IconAgentPresetOutlineMedium size={16}></IconAgentPresetOutlineMedium>{:else if id === 'plugins'}<IconPersonalizationOutlineMedium size={16}></IconPersonalizationOutlineMedium>{:else if id === 'archived-sessions'}<IconArchiveOutlineMedium size={16}></IconArchiveOutlineMedium>{:else if id === 'remote-connection'}<IconRemoteConnectionOutlineMedium size={16}></IconRemoteConnectionOutlineMedium>{:else}<IconSettingsOutlineMedium size={16}></IconSettingsOutlineMedium>{/if}{/snippet}
<div class={css.overlay} role={"presentation"}><div class={css.mask} aria-hidden={"true"} onclick={primaryClick(onClose)}></div><div bind:this={panel.current} tabindex={-1} data-shortcut-modal={"settings"} class={css.panel} role={"dialog"} aria-modal={"true"} aria-labelledby={titleId}><div class={css.navTitle} id={titleId} tabindex={-1} data-modal-autofocus={active === undefined ? '' : undefined}><ForwardSlot request={renderSlot('settings.header', {})} /></div><nav class={css.nav}><div class={css.navList}>{#each rows as row (row.id)}<button type={"button"} class={clsx(css.navCell, row.id === active && css.active)} aria-current={row.id === active ? 'true' : undefined} data-modal-autofocus={row.id === active ? '' : undefined} onfocus={(event) => { event.currentTarget.scrollIntoView({ block: 'nearest', inline: 'nearest' }); }} onclick={primaryClick(() => { onSelect(row.id); })}><span class={css.navIcon} aria-hidden={"true"}><ForwardSlot request={renderSlot('settings.section.icon', { size: 16, active: row.id === active }, {only: row.id})}>{#snippet fallback()}{@render navIcon(row.id)}{/snippet}</ForwardSlot></span><span class={css.navLabel}>{row.label}</span></button>{/each}</div></nav><div class={css.header}><div class={css.actions}><ForwardSlot request={renderSlot('settings.action', {})} /></div><button type={"button"} class={css.close} onclick={primaryClick(onClose)}><IconCloseOutlineRegular size={14}></IconCloseOutlineRegular><span class={css.hiddenLabel}><ForwardSlot request={renderSlot('settings.close', {})} /></span></button></div><div class={css.options}>{#if active !== undefined}<FactoryOutlet request={renderFactorySlot('settings.section.view', { id: active, close: onClose })} />{/if}</div></div></div>
